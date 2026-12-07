//! Single-writer tile flags in the wave32 local-shadow trace replacements.
//! The wave ballot and pre-existing flag are unchanged; the racing UAV
//! store/load/store is replaced by one write per tile.

#[test]
fn quarter_and_eighth_lane_maps_elect_exactly_one_writer_per_tile() {
    let mut quarter = [[0u32; 16]; 2];
    let mut eighth = [[0u32; 8]; 4];
    for lane in 0u32..32 {
        let x = lane % 8;
        let y = lane / 8;
        let half_x = x >> 1;
        let u = (((y << 2) & 4) | (x & 1)) + (half_x & 0x7fff_fffe);
        let quarter_y = (y & !1) | (half_x & 1);
        let quarter_tile = u >> 2;
        let quarter_lane = (u & 3) | (quarter_y << 2);
        quarter[quarter_tile as usize][quarter_lane as usize] += 1;
        let eighth_tile = (u >> 2) + (y & !1);
        let eighth_lane = (u & 3) | ((half_x & 1) << 2);
        eighth[eighth_tile as usize][eighth_lane as usize] += 1;
    }
    assert_eq!(quarter, [[1; 16]; 2]);
    assert_eq!(eighth, [[1; 8]; 4]);
}

#[test]
fn flag_merge_preserves_both_bits_and_the_pre_or_value() {
    for ballot in [false, true] {
        for old_flag in 0u32..256 {
            let base = if ballot { 2 } else { 0 };
            let merged = base | (old_flag & 16);
            assert_eq!(merged & 2, base);
            assert_eq!(merged & 16, old_flag & 16);
            assert_eq!(merged & !18, 0);
        }
    }
}

#[test]
fn replacements_keep_single_writer_and_eighth_pre_or_value() {
    let half = include_str!("../../../shaders/replace/002e93a6cc2aa355.compute.hlsl");
    let quarter = include_str!("../../../shaders/replace/0e64f14fae060d04.compute.hlsl");
    let eighth = include_str!("../../../shaders/replace/96ccb14ef981fd85.compute.hlsl");
    let adaptive = include_str!("../../../shaders/replace/dbdbf36298727135.compute.hlsl");
    for (source, guard, write, removed) in [
        (
            half,
            "if (WaveIsFirstLane())",
            "heap_rwtex2d_float(_15434)[uint2(_270, _271)] = asfloat((_15428 ? 2u : 0u) | (_306 & 16u)).x;",
            "WaveReadLaneFirst(asuint(heap_rwtex2d_float(_15434)[uint2(_270, _271)]",
        ),
        (
            quarter,
            "if (WaveGetLaneIndex() == shadow_tile_leader(true))",
            "heap_rwtex2d_float(_15551)[uint2(_302, _303)] = asfloat((_15545 ? 2u : 0u) | (16u & _320)).x;",
            "asuint(heap_rwtex2d_float(_15551)[uint2(_302, _303)]",
        ),
        (
            eighth,
            "if (WaveGetLaneIndex() == shadow_tile_leader(false))",
            "heap_rwtex2d_float(_15587)[uint2(_287, _286)] = asfloat(_15614 | (16u & _304)).x;",
            "float4 _15611 = heap_rwtex2d_float",
        ),
        (
            adaptive,
            "if (WaveIsFirstLane())",
            "heap_RWTexture2D_float4(_17645)[uint2(_360, _361)] = asfloat((_17624 ? 2u : 0u) | (_366 & 16u)).x;",
            "WaveReadLaneFirst(asuint(heap_RWTexture2D_float4(_17645)[uint2(_360, _361)]",
        ),
    ] {
        let compact = source.split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(compact.contains(&format!("{guard} {{ {write} }}")));
        assert!(!source.contains(removed));
        assert!(source.contains("[WaveSize(32)]"));
        assert!(source.contains("[numthreads(32, 1, 1)]"));
    }
    assert!(eighth.contains("uint _15614 = _15581 ? 2u : 0u;"));
    assert!(eighth.contains("uint _21690 = _15614;"));
}

// Reference the original per-thread address calculation rather than the
// replacement's bit masks. Each group has one 32-lane wave.
fn original_tile(lane: u32, quarter: bool) -> u32 {
    let x = lane % 8;
    let y = lane / 8;
    let half_x = x >> 1;
    let u = (((y << 2) & 4) | (x & 1)) + (half_x & 0x7fff_fffe);
    if quarter { u >> 2 } else { (u >> 2) + (y & !1) }
}

fn tile_mask(lane: u32, quarter: bool) -> u32 {
    if quarter {
        0x00ff_00ff << (lane & 8)
    } else {
        0xff << (lane & 24)
    }
}

// Integer bounds and sums, including wrapping addition as in the original
// uint shared-memory accumulators.
type Stats = [u32; 6];
const NEUTRAL: Stats = [u32::MAX, 0, u32::MAX, 0, 0, 0];

fn merge(a: Stats, b: Stats) -> Stats {
    [
        a[0].min(b[0]),
        a[1].max(b[1]),
        a[2].min(b[2]),
        a[3].max(b[3]),
        a[4].wrapping_add(b[4]),
        a[5].wrapping_add(b[5]),
    ]
}

fn reduce_model(inputs: [Stats; 32], live: u32, quarter: bool) -> [Stats; 32] {
    let mut result = [NEUTRAL; 32];
    if live == u32::MAX {
        result = inputs;
        let steps = if quarter {
            &[1, 2, 4, 16][..]
        } else {
            &[1, 2, 4][..]
        };
        for &step in steps {
            let before = result;
            for lane in 0..32 {
                result[lane] = merge(before[lane], before[lane ^ step]);
            }
        }
    } else {
        let mut peers = live;
        while peers != 0 {
            let peer = peers.trailing_zeros();
            for lane in 0u32..32 {
                if live & (1 << lane) != 0 && tile_mask(lane, quarter) & (1 << peer) != 0 {
                    result[lane as usize] = merge(result[lane as usize], inputs[peer as usize]);
                }
            }
            peers &= peers - 1;
        }
    }
    result
}

#[test]
fn masks_match_original_tiles_and_elect_a_live_leader() {
    for quarter in [false, true] {
        for lane in 0u32..32 {
            let reference = (0u32..32)
                .filter(|&peer| original_tile(peer, quarter) == original_tile(lane, quarter))
                .fold(0u32, |mask, peer| mask | (1 << peer));
            assert_eq!(tile_mask(lane, quarter), reference);
            for live in [
                u32::MAX,
                0xaaaa_aaaa,
                0x5555_5555,
                1 << lane,
                0x8000_0001,
                0x0123_4567,
            ] {
                if live & (1 << lane) == 0 {
                    continue;
                }
                let leader = (live & reference).trailing_zeros();
                assert_ne!(live & (1 << leader), 0);
                assert_eq!(original_tile(leader, quarter), original_tile(lane, quarter));
            }
        }
    }
}

#[test]
fn full_and_sparse_tile_reductions_match_scalar_reference() {
    let mut rng = 0x63ba_948eu32;
    let mut next = || {
        rng ^= rng << 13;
        rng ^= rng >> 17;
        rng ^= rng << 5;
        rng
    };
    for quarter in [false, true] {
        for case in 0..1024 {
            let live = match case {
                0 => u32::MAX,
                1 => 0xaaaa_aaaa,
                2 => 0x5555_5555,
                3 => 0x8000_0001,
                4..=35 => 1 << (case - 4),
                _ => next(),
            };
            let inputs = std::array::from_fn(|_| {
                let v = next() & 255;
                let c = next() & 3;
                [v.min(127), v.max(127), c.min(1), c.max(1), next(), next()]
            });
            let actual = reduce_model(inputs, live, quarter);
            for lane in 0u32..32 {
                if live & (1 << lane) == 0 {
                    continue;
                }
                let expected = (0u32..32)
                    .filter(|&peer| {
                        live & (1 << peer) != 0
                            && original_tile(peer, quarter) == original_tile(lane, quarter)
                    })
                    .fold(NEUTRAL, |s, peer| merge(s, inputs[peer as usize]));
                assert_eq!(
                    actual[lane as usize], expected,
                    "quarter={quarter} live={live:08x} lane={lane}"
                );
            }
        }
    }
}

#[test]
fn replacement_reductions_do_not_reintroduce_shared_accumulator_races() {
    let helper = include_str!("../../../shaders/replace/shadow_tile_reduce.hlsli");
    assert!(helper.contains("0x00ff00ffu << (lane & 8u)"));
    assert!(helper.contains("0xffu << (lane & 24u)"));
    for step in [1, 2, 4, 16] {
        assert!(helper.contains(&format!("shadow_tile_step(bounds, sums, lane ^ {step}u)")));
    }
    assert!(helper.contains("if (live == 0xffffffffu)"));
    assert!(helper.contains("while (live != 0u)"));
    assert!(helper.contains("uint peer = firstbitlow(live);"));
    assert!(!helper.contains("Interlocked"));
    assert!(!helper.contains("GroupMemoryBarrier"));
    for (source, old_accumulator, old_selector, mode) in [
        (
            include_str!("../../../shaders/replace/0e64f14fae060d04.compute.hlsl"),
            "_91[_19208]",
            "_91[_19578]",
            "true",
        ),
        (
            include_str!("../../../shaders/replace/96ccb14ef981fd85.compute.hlsl"),
            "_92[_22263]",
            "_92[_22651]",
            "false",
        ),
    ] {
        assert!(source.contains(&format!(
            "shadow_tile_reduce(tile_bounds, tile_sums, {mode});"
        )));
        assert!(source.contains("tile_selector = WaveReadLaneAt(tile_selector, tile_leader);"));
        assert!(!source.contains(old_accumulator));
        assert!(!source.contains(old_selector));
    }
}
