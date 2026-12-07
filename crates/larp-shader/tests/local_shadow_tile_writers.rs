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
            "if (0u == _345)",
            "heap_rwtex2d_float(_15551)[uint2(_302, _303)] = asfloat((_15545 ? 2u : 0u) | (16u & _320)).x;",
            "asuint(heap_rwtex2d_float(_15551)[uint2(_302, _303)]",
        ),
        (
            eighth,
            "if (0u == _382)",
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
