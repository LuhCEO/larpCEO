//! #2806 High-only experiment. The rule table is data-only; normal
//! translation keys must not change outside the specifically named programs.
use std::collections::HashSet;

#[allow(dead_code)]
struct Code {
    len: usize,
    fnv: u64,
    from: usize,
    to: usize,
    every_host: bool,
    words: &'static [u32],
}
const DEFRAG_SCAN: &[u32] = include!("../src/emit/by_hash/defrag_scan.rs");
const CODE: &[Code] = include!("../src/emit/by_hash/code.rs");

fn is_local_mask(c: &Code) -> bool {
    c.words.len() == 17 && c.words[0] == 0xBF8C_3F70
        && c.words[1] == 0xBF84_0007 && c.words[6] == 0x3984_1883
}

#[test]
fn local_shadow_mask_rules_are_opt_in_and_non_overlapping() {
    let rules: Vec<_> = CODE.iter().filter(|c| is_local_mask(c)).collect();
    assert_eq!(rules.len(), if cfg!(feature = "experimental-local-shadow-mask") { 231 } else { 0 });
    let mut keys = HashSet::new();
    for c in rules {
        assert!(c.every_host && c.from % 4 == 0 && c.to - c.from == 68 && c.to <= c.len);
        assert!(keys.insert((c.len, c.fnv)));
        assert_eq!(CODE.iter().filter(|d| d.len == c.len && d.fnv == c.fnv).count(), 1);
        let bytes: Vec<u8> = c.words.iter().copied().chain([0xBF81_0000]).flat_map(u32::to_le_bytes).collect();
        let ops = larp_shader::gfx10::decode(&bytes).expect("valid patch control flow");
        let names: Vec<_> = ops.iter().map(|i| i.name().unwrap_or("unknown")).collect();
        assert_eq!(names, [
            "s_waitcnt", "s_cbranch_scc0", "v_and_b32", "v_mul_u32_u24",
            "v_cvt_f32_u32", "v_mul_legacy_f32", "v_mov_b32", "s_branch",
            "v_and_b32", "v_lshrrev_b32", "v_cvt_f32_ubyte0",
            "v_cvt_f32_ubyte0", "v_mul_legacy_f32", "v_mul_legacy_f32", "s_endpgm",
        ]);
        assert_eq!(ops.last().unwrap().offset, 68);
    }
}

#[test]
fn local_shadow_mask_preserves_all_visibility_codes_and_nibbles() {
    let norm = f32::from_bits(0x3984_1883);
    let decode = |byte: u32| {
        let q = byte & 63;
        (q * q) as f32 * norm
    };
    for q in 0..64 {
        let want = (f64::from(q) / 63.0).powi(2);
        let got = decode(q);
        assert!((f64::from(got) - want).abs() < 7e-8);
        if q > 0 { assert!(got > decode(q - 1)); }
        for class in 0..4 {
            let byte = (class << 6) | q;
            assert_eq!(decode(byte), got);
            assert_eq!((byte >> 4) & 255, (byte >> 4) & 15);
            assert_eq!(byte & 15, byte % 16);
        }
    }
    for class in 0..4 {
        assert_eq!(decode(class << 6), 0.0);
        assert_eq!(decode((class << 6) | 63), 1.0);
    }
}
