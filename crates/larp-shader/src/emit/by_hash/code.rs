// The entries of `by_hash::CODE`: data only, read by the code there (which says what
// an entry means); not part of the translator's identity (`crate::sources`): each
// program's cache key takes what applies to it (`crate::emit::rules_for`).
{
// PS_PedTexturedCutOutTint_Zero's entry into its ordered section with no earlier wave to
// wait for: the stretch of the entries of its ten builds below, from the first read of
// s18 (+0x00) to the last read of the exiting wave's id (+0x88). The words are those of
// the title's code but the nine marked.
const POPS_NOTHING_TO_WAIT_FOR: &[u32] = &[
    0xBE81_0380, // +0x00 s_mov_b32 s1, 0 (s_bfe_u32 s1, s18, 28, 2 in the title's code: the packer)
    0xBF80_0000, // +0x04 s_nop 0 (the literal of the s_bfe_u32)
    0x7E18_0F0C, // +0x08 v_cvt_u32_f32 v12, v12
    0x7E1C_0F0E, // +0x0c v_cvt_u32_f32 v14, v14
    0xBE82_0381, // +0x10 s_mov_b32 s2, 1 (s_bfe_u32 s2, s18, 0, 10: the wave's own id)
    0xBF80_0000, // +0x14 s_nop 0
    0x7E16_0F0B, // +0x18 v_cvt_u32_f32 v11, v11
    0x8F01_8101, // +0x1c s_lshl_b32 s1, s1, 1
    0x3418_1886, // +0x20 v_lshlrev_b32 v12, 6, v12
    0x341C_1C8B, // +0x24 v_lshlrev_b32 v14, 11, v14
    0xBE85_0380, // +0x28 s_mov_b32 s5, 0 (s_bfe_u32 s5, s18, 16, 10: the newest overlapped wave's id)
    0xBF80_0000, // +0x2c s_nop 0
    0xBE84_0702, // +0x30 s_not_b32 s4, s2
    0xBE80_0380, // +0x34 s_mov_b32 s0, 0 (s_lshr_b32 s0, s18, 31: whether an earlier wave overlaps)
    0x8801_8101, // +0x38 s_or_b32 s1, s1, 1
    0x8105_0405, // +0x3c s_add_i32 s5, s5, s4
    0xD772_000B, // +0x40 v_or3_b32 v11, v12, v11, v14
    0x043A_170C, // +0x44
    0x7E08_0F04, // +0x48 v_cvt_u32_f32 v4, v4
    0xBF06_8000, // +0x4c s_cmp_eq_u32 s0, 0
    0xB981_1019, // +0x50 s_setreg_b32 hwreg(HW_REG_POPS_PACKER, 0, 3), s1
    0x8580_807E, // +0x54 s_cselect_b64 s[0:1], exec, 0
    0x8102_0481, // +0x58 s_add_i32 s2, 1, s4 (src_pops_exiting_wave_id for the 1)
    0x3418_1690, // +0x5c v_lshlrev_b32 v12, 16, v11
    0x3616_08FF, // +0x60 v_and_b32 v11, lit(0x0000ffff), v4
    0x0000_FFFF, // +0x64
    0xBF08_0502, // +0x68 s_cmp_gt_u32 s2, s5
    0x8582_807E, // +0x6c s_cselect_b64 s[2:3], exec, 0
    0xD76F_0004, // +0x70 v_lshl_or_b32 v4, v11, 4, 15
    0x023D_090B, // +0x74
    0x8880_0200, // +0x78 s_or_b64 s[0:1], s[0:1], s[2:3]
    0x87EA_007E, // +0x7c s_and_b64 vcc, exec, s[0:1]
    0xBF87_0004, // +0x80 s_cbranch_vccnz to +0x94 (past the wait)
    0xBF8E_FFFF, // +0x84 s_sleep 0xffff
    0x8100_0481, // +0x88 s_add_i32 s0, 1, s4 (src_pops_exiting_wave_id for the 1)
];
// #2806, experimental High-only mask decode. The PoissonDisc writer's
// R8_UINT atlas stores class:2 | sqrt(visibility):6; the TL_PS consumer
// treats the full byte as linear visibility. A capture matched the same
// atlas/table resources on both sides, including 64 byte-identical comparisons.
//
// Only the atlas-loaded full-byte arm changes: q = byte & 63, v = q*q/3969.
// The integer square is exact (0..3969); one float conversion and multiply
// retain all 64 values, including exact 0 and 1. The preceding constant-tile
// arm, light strength, other material math, and temporal history are untouched.
// Hoist identical vmcnt(0) waits before the scalar branch (no SCC change).
// For the R8_UINT atlas, the old four-bit high extraction equals shifting
// right by 4; the following byte conversion therefore retains exactly the
// original nibble. This gives one dword for the additional full-byte decode.
// Both branches keep their original two destination registers and join;
// no branch targets enter the replaced interval except its own nibble arm.
// This experimental build must not be used with Low/default or mixed
// full-byte formats; the application requires explicit opt-in and High.
#[cfg(feature = "experimental-local-shadow-mask")]
const fn local_mask_words(b: u32, lo: u32, hi_out: u32, lo_out: u32) -> [u32; 17] {
    const fn vop2(op: u32, dst: u32, src0: u32, src1: u32) -> u32 {
        op | (dst << 17) | (src1 << 9) | src0
    }
    const fn vop1(op: u32, dst: u32, src0: u32) -> u32 {
        op | (dst << 17) | src0
    }
    [
        0xBF8C_3F70, // s_waitcnt vmcnt(0)
        0xBF84_0007, // s_cbranch_scc0 +7 (packed-nibble arm)
        vop2(0x3600_0000, b, 128 + 63, b), // v_and_b32 b, 63, b
        vop2(0x1600_0000, b, 256 + b, b), // v_mul_u32_u24 b, b, b
        vop1(0x7E00_0C00, b, 256 + b), // v_cvt_f32_u32 b, b
        vop2(0x0E00_0000, hi_out, 255, b), // v_mul_legacy_f32 hi_out, 1/3969, b
        0x3984_1883, // f32(1/3969)
        vop1(0x7E00_0200, lo_out, 256 + hi_out), // v_mov_b32 lo_out, hi_out
        0xBF82_0008, // s_branch +8 (join)
        vop2(0x3600_0000, lo, 128 + 15, b), // v_and_b32 lo, 15, b
        vop2(0x2C00_0000, b, 128 + 4, b), // v_lshrrev_b32 b, 4, b (R8_UINT)
        vop1(0x7E00_2200, lo, 256 + lo), // v_cvt_f32_ubyte0 lo, lo
        vop1(0x7E00_2200, b, 256 + b), // v_cvt_f32_ubyte0 b, b
        vop2(0x0E00_0000, lo_out, 255, lo), // v_mul_legacy_f32 lo_out, 1/15, lo
        0x3D88_8889,
        vop2(0x0E00_0000, hi_out, 255, b), // v_mul_legacy_f32 hi_out, 1/15, b
        0x3D88_8889,
    ]
}


// Nine additional consumers have an s_nop after the original scalar branch.
// Keep their 72-byte interval and the same decode/branch sequence. The two
// paths meet at the trailing nop, then the original common successor.
#[cfg(feature = "experimental-local-shadow-mask")]
const fn local_mask_words_padded(b: u32, lo: u32, hi_out: u32, lo_out: u32) -> [u32; 18] {
    let core = local_mask_words(b, lo, hi_out, lo_out);
    let mut words = [0xBF80_0000; 18];
    let mut i = 0;
    while i < core.len() {
        words[i] = core[i];
        i += 1;
    }
    words
}

&[
    // CS_DefragHeap_ComputeRelocations: thread groups of 128, two console waves, LDS.
    //
    // What the program does, between its `s_barrier`s (LDS offsets in bytes):
    //   0x000-0x0b0  thread 0 zeroes LDS[0], [4], [8] and copies six constants to [12]..[32].
    //   0x0b4-0x5e4  the scan. Threads 0..63 (`v_cmpx_gt_u32 64, v0` at 0xcc: console wave 0)
    //                walk the heap's blocks up from the first (LDS[20]) and list the free ones
    //                of two units or more: tag word to LDS[0x2024 + 4n], footer offset to
    //                LDS[0x3024 + 4n], count in LDS[4]. Threads 64..127 (the other lanes, 0x34c:
    //                wave 1) walk down from the last block's footer (LDS[16]) and list the used
    //                ones: tag word to LDS[0x24 + 4n], header offset to LDS[0x1024 + 4n], count
    //                in LDS[0].
    //   0x5e8-0x618  thread 0 clamps both counts to the lists' capacity (LDS[12]).
    //   0x61c-0x8f4  every thread t takes the used blocks t, t + 128, ... and looks for room in
    //                the free blocks in list order, claiming it with `ds_cmpst_rtn_b32` on the
    //                free block's word (retried until it holds or the room is gone); a block
    //                that found room takes a slot of the output with `ds_add_rtn_u32` on LDS[8].
    //   0x8f8-0xa68  per thread: the lists' tags written back to the heap.
    //   0xa6c-       thread 0 writes (LDS[8], 1, 1), the number of moves, to a buffer of its
    //                own (by its shape the arguments of a later dispatch).
    //
    // What the two console waves of a group share through LDS. In the scan: nothing but the
    // constants thread 0 wrote before the first barrier. Wave 0 reads and writes LDS[4] and the
    // lists at 0x2024 and 0x3024 only; wave 1 LDS[0] and the lists at 0x24 and 0x1024 only.
    // After the barrier at 0x5e4 they share everything, and the code is written for that: the
    // counts and the lists are only read (0x624-0x6cc, 0x8cc, 0x900-0xa28) except the free
    // blocks' words, which change by compare-and-store alone (0x7a4), and LDS[8], by atomic
    // add alone (0x898). No lane relies on what another lane of its wave did an instruction
    // earlier, so from 0x5e4 on the program is right a lane at a time, as every multi-wave
    // program with LDS is translated; the order in which threads win a free block or an output
    // slot is as open on the console (its two waves race) as on the host.
    //
    // The scan is the part that needs a wave of 64, and no exchange between host waves can
    // give it one: the two console waves run different loops for different numbers of rounds,
    // so a group barrier inside either would wait for threads that never come. But the scan is
    // a serial walk that the console only spreads over a wave. Each round takes the next 64
    // blocks: lane i walks i blocks on from the round's first (0x15c-0x1d0, the loop that ends
    // for a lane when `s21 >= v0`) and holds block i, or -1 once the walk passes the heap's
    // end (0x154, 0x1c8); the lanes whose block qualifies (0x214-0x234) take the list slots
    // LDS[4] + `v_mbcnt` (0x24c-0x26c) and store while the slot is below the capacity
    // (0x274-0x288); lane 63 adds `s_bcnt1_i32_b64` of them to LDS[4] (0x2b4-0x2c4) and, if
    // it held a block, the list is not full and the heap not at its end, steps to block 64
    // (0x2d8-0x31c), which `v_readlane_b32 ..., 63` hands the next round as its first
    // (0x32c-0x348). So block n of the walk is lane n % 64 of round n / 64, its list slot is
    // the number of qualifying blocks before it, and the walk goes on, round by round, to the
    // heap's end or to the first round's end at which the count has reached the capacity
    // (blocks that qualify past the capacity are counted and not stored; the clamp at 0x5e8
    // takes the count back). Wave 1's scan (0x34c-0x5d8) is the same downwards with `v0 - 64`
    // for the lane, a signed compare against the first block (0x3f4, 0x468, 0x578) and "used"
    // (0x4b8) for the test.
    //
    // The replacement is that walk, done once by one lane for each console wave (thread 0
    // for wave 0, thread 64 for wave 1; all other threads skip it): the same blocks' tags
    // loaded (each once, where the console's lanes load it up to 64 times over) and no
    // other dword of the heap, the same words to the same LDS dwords, the same final counts.
    // It keeps the console's rounds (an inner loop of 64, an outer one), so no loop runs
    // more often than the console's, which matters where the translation cuts loops short
    // (`lower::LOOP_LIMIT`). It has no cross-lane instruction, and it is itself valid console
    // code with the same result. Registers: it writes v5..v12 and s2, s3, which the code after
    // 0x5dc sets before reading (the console's scan leaves v2, v5..v11, v14, v15 and
    // s2..s7, s14, s18..s25 behind as scratch too); it reads v0, v4, v24, v25 and the heap's
    // descriptor (s8..s11) and touches no other register.
    //
    // Checked outside the translator by interpreting both codes, the console's in waves of 64
    // and the replacement a lane at a time, on well-formed and on arbitrary heaps: LDS after
    // the scan and the heap dwords read are identical, and so are the program's final outputs
    // wherever the order of the atomics is fixed.
    // The program 02384a60fda6f2d0 (the first 16 hex digits of its container's BLAKE3).
    Code {
        len: 2880,
        fnv: 0xbb0a_7864_d480_5479,
        from: 0xcc,
        to: 0x5dc,
        every_host: false,
        words: DEFRAG_SCAN,
    },
    // The same program in another build, 22338086ea4c5364: 2880 bytes too, and outside
    // 0xcc..0x5dc its instruction words are those of 02384a60fda6f2d0 but for the payloads of the
    // two `v_nop`s at 0x0 and 0xc. Inside, the compiler ordered independent instructions
    // otherwise: the moves at 0x130/0x138, 0x208/0x20c and 0x3d4/0x3d8 swapped, the operands of
    // `s_and_b64` at 0x230 commuted. So what the replacement reads (v0, v4, v24, v25, s8..s11,
    // set before 0xcc) and what the code after 0x5dc reads of it are the same.
    Code {
        len: 2880,
        fnv: 0xd18d_1f34_9527_02ae,
        from: 0xcc,
        to: 0x5dc,
        every_host: false,
        words: DEFRAG_SCAN,
    },
    // CalcChunkOffsets (the tessellation's compute pass): the mesh dispatch record it writes.
    //
    // A mesh dispatch of the console has one dimension. Its indirect signature is a single
    // mesh argument of 12 bytes (the title's descriptor at 0x1424794E8), its direct call is
    // always (x, 1, 1) (`gctx_dispatch_mesh` 0x14555E640), and the console's mesh programs
    // read the group's x alone: a record means x groups whatever its second and third
    // dwords hold. On the host the same 12 bytes are the three counts of `DispatchMesh`, and
    // the dispatch runs x * y * z groups. The host reads the record itself, so the rule
    // "x groups" can be kept only where a record is written. Every writer of mesh records
    // stores (x, 1, 1) (the batch cull's InitArgs; the frame heap's defaults, the title's
    // constant at 0x14615D5E0) but this program: at 0x24c it stores v[4:7] = (the groups of
    // the three chunk sizes summed at 0x224, 0, 0, 0), the record
    // `pass_meshlet_tess_draw_groups_q` 0x14325B330 executes, which on the host is a dispatch
    // of x * 0 * 0 groups: every tessellated draw empty.
    //
    // The replacement stores (x, 1, 1, 0): the two moves of 0 into v5 and v6 at 0x1c4 and
    // 0x1c8 become moves of 1. Nothing reads v5 or v6 between them and the store at 0x24c
    // (the stores at 0x230-0x240 take v[14:17], v[0:3] and v[10:13]), and v7, the record's
    // fourth dword, stays 0. On the console the code is as valid and draws the same.
    // The program 792af18f4ca4c474 (the first 16 hex digits of its container's BLAKE3).
    Code {
        len: 768,
        fnv: 0x89a2_528d_b866_59d0,
        from: 0x1c4,
        to: 0x1cc,
        every_host: true,
        words: &[
            0x7E0A_0281, // 1c4 v_mov_b32 v5, 1
            0x7E0C_0281, // 1c8 v_mov_b32 v6, 1
        ],
    },
    // PS_PedTexturedCutOutTint_Zero, ten builds: the console's lowering of rasterizer-ordered
    // views (primitive-ordered pixel shading). Their stage word SPI_SHADER_PGM_RSRC2_PS (stage
    // data +0x128) has LOAD_COLLISION_WAVEID (bit 25) set, the only ten of the title's pixel
    // programs with it, so the hardware loads the collision wave id into s18, the register
    // after the user registers. The stretch (`POPS_NOTHING_TO_WAIT_FOR`, at 0x2d3c in the
    // builds of 12,544 bytes of code and at 0x2f94 in those of 13,120; the same words in all
    // ten) decodes it: bits 28-29 the packer, written to HW_REG_POPS_PACKER (+0x50); bits 0-9
    // the wave's own id; bits 16-25 the newest earlier wave that covers a pixel of this one;
    // bit 31 whether there is one. With bit 31 clear, s[0:1] = EXEC (+0x54) and the branch at
    // +0x80 skips the wait; else, unless the newest overlapped wave has already gone, the wave
    // sleeps at +0x84 and reads src_pops_exiting_wave_id (operand 239) until it has. Behind
    // the stretch the program reads and writes three UAVs at the pixel (the images of the
    // table at 0x1de0, 0x1e00, 0x1e60: loads with glc dlc, stores with glc) and sends
    // MSG_ORDERED_PS_DONE.
    //
    // The host has neither value, and the translator refuses both. The replacement decodes
    // the collision wave id 1 (wave 1, packer 0, nothing overlapping: bit 31 clear) and reads
    // 1 for the exiting wave. For a wave that has nothing to wait for, that is the title's own
    // path: s[0:1] = EXEC, the branch skips the wait. What differs is only in values nothing
    // reads behind the stretch: s1, s2, s4, s5, SCC and the packer's field (s[0:1], s[4:5] and
    // VCC are written right after it, s[2:3] before any read on either way on, the fall-through
    // and the branch to the end of the section). The exiting id is 1 and not 0 so that the
    // loop, if it were entered, would leave after one round (1 + !1 = 0xffffffff is above
    // s5 = 0 + !1); with 0 it would never leave.
    //
    // Every wave so runs the section at once, with no wait of its own: the ordering the
    // console's wait gives comes from the three UAVs declared rasterizer ordered
    // (`by_hash::ORDERED_VIEWS`), under which the host orders the accesses of overlapping
    // fragments at one pixel in primitive order.
    // The program 8c5ae9ea0f2158eb (the first 16 hex digits of its container's BLAKE3).
    Code {
        len: 12544,
        fnv: 0xc0b5_fee4_8189_eac6,
        from: 0x2d3c,
        to: 0x2dc8,
        every_host: true,
        words: POPS_NOTHING_TO_WAIT_FOR,
    },
    // The same, a76619e2dcb45652.
    Code {
        len: 12544,
        fnv: 0x0d3d_a701_c314_2bfc,
        from: 0x2d3c,
        to: 0x2dc8,
        every_host: true,
        words: POPS_NOTHING_TO_WAIT_FOR,
    },
    // The same, aafcf40b30b9df18.
    Code {
        len: 12544,
        fnv: 0x9dae_2159_b3ba_f2da,
        from: 0x2d3c,
        to: 0x2dc8,
        every_host: true,
        words: POPS_NOTHING_TO_WAIT_FOR,
    },
    // The same, c1dacd75698a5db8.
    Code {
        len: 12544,
        fnv: 0x360c_f888_fda3_ba53,
        from: 0x2d3c,
        to: 0x2dc8,
        every_host: true,
        words: POPS_NOTHING_TO_WAIT_FOR,
    },
    // The same, c94ff21793ffd81e.
    Code {
        len: 12544,
        fnv: 0xb9e3_5213_7512_6957,
        from: 0x2d3c,
        to: 0x2dc8,
        every_host: true,
        words: POPS_NOTHING_TO_WAIT_FOR,
    },
    // The same, f0296ce9fbe481cb.
    Code {
        len: 12544,
        fnv: 0x6e52_c079_642e_05b6,
        from: 0x2d3c,
        to: 0x2dc8,
        every_host: true,
        words: POPS_NOTHING_TO_WAIT_FOR,
    },
    // The same, 09cee52e3ebbdf51.
    Code {
        len: 13120,
        fnv: 0xafe8_a8de_c021_bf16,
        from: 0x2f94,
        to: 0x3020,
        every_host: true,
        words: POPS_NOTHING_TO_WAIT_FOR,
    },
    // The same, 1b1bee1ab00a82b5.
    Code {
        len: 13120,
        fnv: 0x666d_e27d_4f9d_bbb1,
        from: 0x2f94,
        to: 0x3020,
        every_host: true,
        words: POPS_NOTHING_TO_WAIT_FOR,
    },
    // The same, 5ac9e7769a54e90c.
    Code {
        len: 13120,
        fnv: 0x05f9_7ee1_33cf_94b3,
        from: 0x2f94,
        to: 0x3020,
        every_host: true,
        words: POPS_NOTHING_TO_WAIT_FOR,
    },
    // The same, bb3f113d13bd2788.
    Code {
        len: 13120,
        fnv: 0x3865_f318_9dcb_baa7,
        from: 0x2f94,
        to: 0x3020,
        every_host: true,
        words: POPS_NOTHING_TO_WAIT_FOR,
    },
    // PS_VoxelizeVisiblity: v56 is a park for scalars, lanes 0-4 (`v_writelane_b32` /
    // `v_readlane_b32`, and no other instruction names v56). The lane mask s[34:35] is parked
    // in lanes 3 and 4 at 0xa18/0xa38 and taken back at 0xe44/0xe4c; later, in the block
    // 0x2dac-0x31f0, which only the fall-through enters and leaves (no branch from outside
    // lands in 0x2dfc-0x3188 and none inside leaves it), s59 alone is parked in lane 3
    // (0x2df8) and taken back (0x3184). Where the two ways meet behind that block (0x3378),
    // the translator holds lane 3 as a mask on one edge and an opaque scalar on the other, and
    // refuses the program at 0x1020 ("an opaque lane mask"), though nothing reads lane 3 after
    // 0x3184 (the only later read of v56 is lane 0, at 0x3c6c, and no branch goes back to
    // 0xe44).
    //
    // The replacement parks s59 in lane 5, which no instruction of the program writes or
    // reads: the lane operand of the `v_writelane_b32` at 0x2df8 (its second word, 0x2dfc) and
    // of the `v_readlane_b32` at 0x3184 (0x3188). The write dominates the read and nothing
    // between writes lane 5, so s59 comes back the same, and lane 3 keeps the mask's low word,
    // which nothing reads either. On the console the code is as valid and does the same. The
    // stretch is every word from 0x2df8 to 0x3188 (whole instructions, from the
    // `v_writelane_b32` to the `v_readlane_b32`), the title's but those two.
    // The program 405bfb31f54125ae (the first 16 hex digits of its container's BLAKE3).
    Code {
        len: 17024,
        fnv: 0xa936_ffd2_ae90_59be,
        from: 0x2df8,
        to: 0x318c,
        every_host: true,
        words: &[
                0xD761_0038, // 2df8 v_writelane_b32 v56, s59 (the lane in the next word)
                0x0001_0A3B, // 2dfc the lane of v_writelane_b32 v56, s59 at 0x2df8: 5 (3 in the title's code)
                0xF408_1504, // 2e00 s_load_dwordx4 s[84:87], s[8:9], 0x000060
                0xFA00_0060, // 2e04
                0x812E_FF68, // 2e08 s_add_i32 s46, s104, lit(0x00000850)
                0x0000_0850, // 2e0c
                0xBE80_045E, // 2e10 s_mov_b64 s[0:1], s[94:95]
                0xBF8C_C07F, // 2e14 s_waitcnt lgkmcnt(0)
                0xF430_052A, // 2e18 s_buffer_load_dwordx16 s[20:35], s[84:87], s31
                0x3E00_0000, // 2e1c
                0xF430_0C2A, // 2e20 s_buffer_load_dwordx16 s[48:63], s[84:87], s92
                0xB800_0000, // 2e24
                0xBF8C_C07F, // 2e28 s_waitcnt lgkmcnt(0)
                0x7E10_0218, // 2e2c v_mov_b32 v8, s24
                0x0210_1014, // 2e30 v_cndmask_b32 v8, s20, v8, vcc
                0xD501_0008, // 2e34 v_cndmask_b32 v8, v8, s28, s[2:3]
                0x0008_3908, // 2e38
                0xD501_0008, // 2e3c v_cndmask_b32 v8, v8, s32, s[4:5]
                0x0010_4108, // 2e40
                0xD501_0008, // 2e44 v_cndmask_b32 v8, v8, s48, s[6:7]
                0x0018_6108, // 2e48
                0xF430_092A, // 2e4c s_buffer_load_dwordx16 s[36:51], s[84:87], s46
                0x5C00_0000, // 2e50
                0xD501_0008, // 2e54 v_cndmask_b32 v8, v8, s52, s[18:19]
                0x0048_6908, // 2e58
                0xD501_0008, // 2e5c v_cndmask_b32 v8, v8, s56, s[12:13]
                0x0030_7108, // 2e60
                0xD501_0008, // 2e64 v_cndmask_b32 v8, v8, s60, s[16:17]
                0x0040_7908, // 2e68
                0xF430_0D2A, // 2e6c s_buffer_load_dwordx16 s[52:67], s[84:87], s88
                0xB000_0000, // 2e70
                0xBF8C_C07F, // 2e74 s_waitcnt lgkmcnt(0)
                0xBEC2_047E, // 2e78 s_mov_b64 s[66:67], exec
                0x3412_1084, // 2e7c v_lshlrev_b32 v9, 4, v8
                0x7E10_0238, // 2e80 v_mov_b32 v8, s56
                0x0210_1034, // 2e84 v_cndmask_b32 v8, s52, v8, vcc
                0xD501_0008, // 2e88 v_cndmask_b32 v8, v8, s60, s[2:3]
                0x0008_7908, // 2e8c
                0xD501_0008, // 2e90 v_cndmask_b32 v8, v8, s64, s[4:5]
                0x0010_8108, // 2e94
                0xBEC0_047E, // 2e98 s_mov_b64 s[64:65], exec
                0xD501_0008, // 2e9c v_cndmask_b32 v8, v8, s36, s[6:7]
                0x0018_4908, // 2ea0
                0xD501_0008, // 2ea4 v_cndmask_b32 v8, v8, s40, s[18:19]
                0x0048_5108, // 2ea8
                0xD501_0008, // 2eac v_cndmask_b32 v8, v8, s44, s[12:13]
                0x0030_5908, // 2eb0
                0xD501_0008, // 2eb4 v_cndmask_b32 v8, v8, s48, s[16:17]
                0x0040_6108, // 2eb8
                0x341C_1085, // 2ebc v_lshlrev_b32 v14, 5, v8
                0x7E28_0509, // 2ec0 v_readfirstlane_b32 s20, v9
                0x7DA4_1214, // 2ec4 v_cmpx_eq_u32 exec, s20, v9
                0xBEC4_047E, // 2ec8 s_mov_b64 s[68:69], exec
                0xBEC6_047E, // 2ecc s_mov_b64 s[70:71], exec
                0x7E30_050E, // 2ed0 v_readfirstlane_b32 s24, v14
                0x7DA4_1C18, // 2ed4 v_cmpx_eq_u32 exec, s24, v14
                0xF408_0F07, // 2ed8 s_load_dwordx4 s[60:63], s[14:15], s20
                0x2800_0000, // 2edc
                0xF40C_0D31, // 2ee0 s_load_dwordx8 s[52:59], s[98:99], s24
                0x3000_0000, // 2ee4
                0xBF8C_C07F, // 2ee8 s_waitcnt lgkmcnt(0)
                0xBF80_0000, // 2eec s_nop 0x0000
                0xBF80_0000, // 2ef0 s_nop 0x0000
                0xF080_010A, // 2ef4 image_sample v8, [v28,v29], s[52:59], s[60:63] dim:SQ_RSRC_IMG_2D
                0x01ED_081C, // 2ef8
                0x0000_001D, // 2efc
                0xBEC6_3A46, // 2f00 s_andn2_wrexec_b64 s[70:71], s[70:71]
                0xBF89_FFF2, // 2f04 s_cbranch_execnz label_2ED0
                0xBEFE_0444, // 2f08 s_mov_b64 exec, s[68:69]
                0xBEC2_3A42, // 2f0c s_andn2_wrexec_b64 s[66:67], s[66:67]
                0xBF89_FFEB, // 2f10 s_cbranch_execnz label_2EC0
                0xBEFE_0440, // 2f14 s_mov_b64 exec, s[64:65]
                0xF430_112A, // 2f18 s_buffer_load_dwordx16 s[68:83], s[84:87], s88
                0xB000_0000, // 2f1c
                0x7E12_0219, // 2f20 v_mov_b32 v9, s25
                0xF430_0D2A, // 2f24 s_buffer_load_dwordx16 s[52:67], s[84:87], s92
                0xB800_0000, // 2f28
                0xBE98_047E, // 2f2c s_mov_b64 s[24:25], exec
                0x0212_1215, // 2f30 v_cndmask_b32 v9, s21, v9, vcc
                0xBE94_047E, // 2f34 s_mov_b64 s[20:21], exec
                0xD501_0009, // 2f38 v_cndmask_b32 v9, v9, s29, s[2:3]
                0x0008_3B09, // 2f3c
                0xD501_0009, // 2f40 v_cndmask_b32 v9, v9, s33, s[4:5]
                0x0010_4309, // 2f44
                0xBF8C_C07F, // 2f48 s_waitcnt lgkmcnt(0)
                0x7E1C_0249, // 2f4c v_mov_b32 v14, s73
                0xD501_0009, // 2f50 v_cndmask_b32 v9, v9, s53, s[6:7]
                0x0018_6B09, // 2f54
                0x021C_1C45, // 2f58 v_cndmask_b32 v14, s69, v14, vcc
                0xD501_0009, // 2f5c v_cndmask_b32 v9, v9, s57, s[18:19]
                0x0048_7309, // 2f60
                0xD501_000E, // 2f64 v_cndmask_b32 v14, v14, s77, s[2:3]
                0x0008_9B0E, // 2f68
                0xD501_0009, // 2f6c v_cndmask_b32 v9, v9, s61, s[12:13]
                0x0030_7B09, // 2f70
                0xD501_000E, // 2f74 v_cndmask_b32 v14, v14, s81, s[4:5]
                0x0010_A30E, // 2f78
                0xD501_0009, // 2f7c v_cndmask_b32 v9, v9, s65, s[16:17]
                0x0040_8309, // 2f80
                0xD501_000E, // 2f84 v_cndmask_b32 v14, v14, s37, s[6:7]
                0x0018_4B0E, // 2f88
                0xD501_000E, // 2f8c v_cndmask_b32 v14, v14, s41, s[18:19]
                0x0048_530E, // 2f90
                0xD501_000E, // 2f94 v_cndmask_b32 v14, v14, s45, s[12:13]
                0x0030_5B0E, // 2f98
                0xD501_000F, // 2f9c v_cndmask_b32 v15, v14, s49, s[16:17]
                0x0040_630E, // 2fa0
                0x341C_1284, // 2fa4 v_lshlrev_b32 v14, 4, v9
                0x341E_1E85, // 2fa8 v_lshlrev_b32 v15, 5, v15
                0xBF80_0000, // 2fac s_nop 0x0000
                0x7E38_050E, // 2fb0 v_readfirstlane_b32 s28, v14
                0x7DA4_1C1C, // 2fb4 v_cmpx_eq_u32 exec, s28, v14
                0xF408_0F07, // 2fb8 s_load_dwordx4 s[60:63], s[14:15], s28
                0x3800_0000, // 2fbc
                0xBE9C_047E, // 2fc0 s_mov_b64 s[28:29], exec
                0xBEA0_047E, // 2fc4 s_mov_b64 s[32:33], exec
                0x7E48_050F, // 2fc8 v_readfirstlane_b32 s36, v15
                0x7DA4_1E24, // 2fcc v_cmpx_eq_u32 exec, s36, v15
                0xF40C_0D31, // 2fd0 s_load_dwordx8 s[52:59], s[98:99], s36
                0x4800_0000, // 2fd4
                0xBF8C_C07F, // 2fd8 s_waitcnt lgkmcnt(0)
                0xBF80_0000, // 2fdc s_nop 0x0000
                0xBF80_0000, // 2fe0 s_nop 0x0000
                0xBF80_0000, // 2fe4 s_nop 0x0000
                0xF080_010A, // 2fe8 image_sample v9, [v26,v27], s[52:59], s[60:63] dim:SQ_RSRC_IMG_2D
                0x01ED_091A, // 2fec
                0x0000_001B, // 2ff0
                0xBEA0_3A20, // 2ff4 s_andn2_wrexec_b64 s[32:33], s[32:33]
                0xBF89_FFF3, // 2ff8 s_cbranch_execnz label_2FC8
                0xBF80_0000, // 2ffc s_nop 0x0000
                0xBEFE_041C, // 3000 s_mov_b64 exec, s[28:29]
                0xBE98_3A18, // 3004 s_andn2_wrexec_b64 s[24:25], s[24:25]
                0xBF89_FFE9, // 3008 s_cbranch_execnz label_2FB0
                0xBEFE_0414, // 300c s_mov_b64 exec, s[20:21]
                0xF430_112A, // 3010 s_buffer_load_dwordx16 s[68:83], s[84:87], s88
                0xB000_0000, // 3014
                0x7E1C_021A, // 3018 v_mov_b32 v14, s26
                0xF430_0D2A, // 301c s_buffer_load_dwordx16 s[52:67], s[84:87], s92
                0xB800_0000, // 3020
                0xBE94_047E, // 3024 s_mov_b64 s[20:21], exec
                0xBE98_047E, // 3028 s_mov_b64 s[24:25], exec
                0x021C_1C16, // 302c v_cndmask_b32 v14, s22, v14, vcc
                0xD501_000E, // 3030 v_cndmask_b32 v14, v14, s30, s[2:3]
                0x0008_3D0E, // 3034
                0xD501_000E, // 3038 v_cndmask_b32 v14, v14, s34, s[4:5]
                0x0010_450E, // 303c
                0xBF8C_C07F, // 3040 s_waitcnt lgkmcnt(0)
                0x7E1E_024A, // 3044 v_mov_b32 v15, s74
                0xD501_000E, // 3048 v_cndmask_b32 v14, v14, s54, s[6:7]
                0x0018_6D0E, // 304c
                0x021E_1E46, // 3050 v_cndmask_b32 v15, s70, v15, vcc
                0xD501_000E, // 3054 v_cndmask_b32 v14, v14, s58, s[18:19]
                0x0048_750E, // 3058
                0xD501_000F, // 305c v_cndmask_b32 v15, v15, s78, s[2:3]
                0x0008_9D0F, // 3060
                0xD501_000E, // 3064 v_cndmask_b32 v14, v14, s62, s[12:13]
                0x0030_7D0E, // 3068
                0xD501_000F, // 306c v_cndmask_b32 v15, v15, s82, s[4:5]
                0x0010_A50F, // 3070
                0xD501_000E, // 3074 v_cndmask_b32 v14, v14, s66, s[16:17]
                0x0040_850E, // 3078
                0xD501_000F, // 307c v_cndmask_b32 v15, v15, s38, s[6:7]
                0x0018_4D0F, // 3080
                0xD501_000F, // 3084 v_cndmask_b32 v15, v15, s42, s[18:19]
                0x0048_550F, // 3088
                0xD501_000F, // 308c v_cndmask_b32 v15, v15, s46, s[12:13]
                0x0030_5D0F, // 3090
                0xD501_0010, // 3094 v_cndmask_b32 v16, v15, s50, s[16:17]
                0x0040_650F, // 3098
                0x341E_1C84, // 309c v_lshlrev_b32 v15, 4, v14
                0x3420_2085, // 30a0 v_lshlrev_b32 v16, 5, v16
                0xBF80_0000, // 30a4 s_nop 0x0000
                0x7E2C_050F, // 30a8 v_readfirstlane_b32 s22, v15
                0x7DA4_1E16, // 30ac v_cmpx_eq_u32 exec, s22, v15
                0xF408_1707, // 30b0 s_load_dwordx4 s[92:95], s[14:15], s22
                0x2C00_0000, // 30b4
                0xBE9C_047E, // 30b8 s_mov_b64 s[28:29], exec
                0xBEA0_047E, // 30bc s_mov_b64 s[32:33], exec
                0x7E2C_0510, // 30c0 v_readfirstlane_b32 s22, v16
                0x7DA4_2016, // 30c4 v_cmpx_eq_u32 exec, s22, v16
                0xF40C_1531, // 30c8 s_load_dwordx8 s[84:91], s[98:99], s22
                0x2C00_0000, // 30cc
                0xBF8C_C07F, // 30d0 s_waitcnt lgkmcnt(0)
                0xBF80_0000, // 30d4 s_nop 0x0000
                0xBF80_0000, // 30d8 s_nop 0x0000
                0xBF80_0000, // 30dc s_nop 0x0000
                0xF080_0108, // 30e0 image_sample v14, v[12:13], s[84:91], s[92:95] dim:SQ_RSRC_IMG_2D
                0x02F5_0E0C, // 30e4
                0xBEA0_3A20, // 30e8 s_andn2_wrexec_b64 s[32:33], s[32:33]
                0xBF89_FFF4, // 30ec s_cbranch_execnz label_30C0
                0xBEFE_041C, // 30f0 s_mov_b64 exec, s[28:29]
                0xBE98_3A18, // 30f4 s_andn2_wrexec_b64 s[24:25], s[24:25]
                0xBF89_FFEB, // 30f8 s_cbranch_execnz label_30A8
                0xBEFE_0414, // 30fc s_mov_b64 exec, s[20:21]
                0x7E18_021B, // 3100 v_mov_b32 v12, s27
                0x7E1A_024B, // 3104 v_mov_b32 v13, s75
                0xBEDE_0400, // 3108 s_mov_b64 s[94:95], s[0:1]
                0x0218_1817, // 310c v_cndmask_b32 v12, s23, v12, vcc
                0x021A_1A47, // 3110 v_cndmask_b32 v13, s71, v13, vcc
                0xD501_000C, // 3114 v_cndmask_b32 v12, v12, s31, s[2:3]
                0x0008_3F0C, // 3118
                0xD501_000D, // 311c v_cndmask_b32 v13, v13, s79, s[2:3]
                0x0008_9F0D, // 3120
                0xBE82_047E, // 3124 s_mov_b64 s[2:3], exec
                0xD501_000C, // 3128 v_cndmask_b32 v12, v12, s35, s[4:5]
                0x0010_470C, // 312c
                0xD501_000D, // 3130 v_cndmask_b32 v13, v13, s83, s[4:5]
                0x0010_A70D, // 3134
                0xD501_000C, // 3138 v_cndmask_b32 v12, v12, s55, s[6:7]
                0x0018_6F0C, // 313c
                0xD501_000D, // 3140 v_cndmask_b32 v13, v13, s39, s[6:7]
                0x0018_4F0D, // 3144
                0xD501_000C, // 3148 v_cndmask_b32 v12, v12, s59, s[18:19]
                0x0048_770C, // 314c
                0xD501_000D, // 3150 v_cndmask_b32 v13, v13, s43, s[18:19]
                0x0048_570D, // 3154
                0xD501_000C, // 3158 v_cndmask_b32 v12, v12, s63, s[12:13]
                0x0030_7F0C, // 315c
                0xD501_000D, // 3160 v_cndmask_b32 v13, v13, s47, s[12:13]
                0x0030_5F0D, // 3164
                0xBE8C_047E, // 3168 s_mov_b64 s[12:13], exec
                0xD501_000C, // 316c v_cndmask_b32 v12, v12, s67, s[16:17]
                0x0040_870C, // 3170
                0xD501_000F, // 3174 v_cndmask_b32 v15, v13, s51, s[16:17]
                0x0040_670D, // 3178
                0x341A_1884, // 317c v_lshlrev_b32 v13, 4, v12
                0x341E_1E85, // 3180 v_lshlrev_b32 v15, 5, v15
                0xD760_003B, // 3184 v_readlane_b32 s59, v56, 5 (3 in the title's code)
                0x0001_0B38, // 3188
        ],
    },
    // CS_TV_Tiled (transmission volumetrics for water): thread groups of 8x8, one console
    // wave; v0, v1 the thread's x and y in the tile. The lanes taken out of EXEC on the way in
    // (outside the image at 0x94; the dry pixels at 0x128, by the test of the two gathers at
    // 0x118 with s6, which store nothing; and at 0x1f0 the lanes whose four texels picked at
    // 0x130-0x148 are all zero, which have stored their defaults at 0x1d4-0x1e4) are never put
    // back but for the wave sums of 0x570-0x6f0, which touch no LDS; each of those
    // `s_cbranch_execz` goes to the `s_endpgm` at 0x3834. So
    // from 0x1f0 (`s_andn2_b64 exec`) EXEC holds the tile's water lanes, or a part of them, at
    // every LDS access below. The tile's shared words: at 0x21c-0x238 thread 0 alone
    // (`v_or_b32 v19, v1, v0`, `v_cmpx_eq_u32 exec, 0, v19` at 0x224, EXEC put back from
    // s[10:11] at 0x238) writes LDS[0] = 0 and LDS[4] = -1 (`ds_write2_b32` at 0x230): the
    // identities of the `ds_max_u32` into LDS[0] at 0x440 and the `ds_min_u32` into LDS[4] at
    // 0x408, whose values are the f16 of a depth over the lane's y and x bytes (0x39c,
    // 0x3ec-0x3fc, 0x434-0x43c). The `ds_read2_b32` at 0x4c4 reads both words back, and
    // 0x4fc-0x530 pick the max lane and the min lane by those coordinate bytes. Nothing else
    // in the program touches LDS.
    //
    // When thread 0 of a tile is a dry pixel and other lanes are water, nothing writes the two
    // words: the min, the max and the two lanes picked from them come from whatever the memory
    // held, which on the host is undefined (a group's shared memory starts with no value). The
    // replacement is the `v_cmpx` at 0x224, so that every water lane writes the same two
    // constants to the same two dwords: the title's initial values in every tile that goes on
    // to use them, since EXEC at 0x408, 0x440 and 0x4c4 is a part of EXEC at 0x230. Nothing
    // between 0x224 and 0x238 reads EXEC but the store, v19 and v20 are written again at 0x24c
    // and 0x254 before any read, and the `v_cmpx` writes no other register. Where thread 0 is
    // water the words get the values they got before. On the console the code is as valid and
    // gives the same words.
    // The program 5dc3b25986622949 (the first 16 hex digits of its container's BLAKE3).
    Code {
        len: 14528,
        fnv: 0xdd96_a4a9_16a1_62b7,
        from: 0x224,
        to: 0x228,
        every_host: true,
        words: &[
            0xBF80_0000, // 224 s_nop 0 (v_cmpx_eq_u32 exec, 0, v19 in the title's code)
        ],
    },
    // TV_Tiled_LocalLights 6f225b641c5b0708: the same tile and the same words as
    // CS_TV_Tiled 5dc3b25986622949 above. EXEC holds the water lanes from 0x200
    // (`s_andn2_b64 exec`; the lanes taken out on the way in are put back only for the wave
    // sums of 0x580-0x700, which touch no LDS, and their `s_cbranch_execz` go to the
    // `s_endpgm` at 0x5794); thread 0 alone (`v_cmpx_eq_u32 exec, 0, v19` at 0x238, EXEC put
    // back at 0x24c) writes LDS[0] = 0 and LDS[4] = -1 (0x244); `ds_min_u32` at 0x41c,
    // `ds_max_u32` at 0x454, `ds_read2_b32` at 0x4e4, the lanes picked by the coordinate bytes
    // from 0x520. The replacement is the `v_cmpx` at 0x238, for the same reason; v19 and v20
    // are written again at 0x260 and 0x268.
    Code {
        len: 22592,
        fnv: 0x8ea4_3934_218a_8a8f,
        from: 0x238,
        to: 0x23c,
        every_host: true,
        words: &[
            0xBF80_0000, // 238 s_nop 0 (v_cmpx_eq_u32 exec, 0, v19 in the title's code)
        ],
    },
    // TV_Tiled_LocalLights 6f225b641c5b0708 again (a second stretch of the same code): the loop
    // over the light bits of one word, 0x3038-0x48bc, inside the loop over the words
    // 0x2f50-0x48c4 ([`WHOLE`]). On entry s0 is the word's bits in range (0x301c: the
    // exchanged first-lane read at 0x3018 ANDed with the wave OR at 0x2fe4), and the compiler
    // carries the bits still to visit through a VGPR: `v_mov_b32 v105, s0` (0x3030) or
    // `v_mov_b32 v105, s6` (0x3038, s6 = s89 ^ s88 from 0x48b4) and back with
    // `v_readfirstlane_b32 s88, v105` (0x3040). The loop ends when one bit is left
    // (`s_cmp_eq_u32 s88, s89`, 0x48b8; s89 = 1 << ff1(s88), 0x3048-0x3050), after at most 32
    // rounds. EXEC at 0x3030 and 0x3038 is the lanes of the region at 0x2ea4 (none taken out
    // until 0x3058; 0x48b0 puts back EXEC of 0x3044), never empty there, so the console's s88
    // is s0, then s6: scalars of the wave. On a host of 32-lane waves the read at 0x3040 stands
    // where not every lane runs and is the host wave's own first lane; a host wave with no lane
    // of the region (the other one has them, or the region's lanes skip at 0x3028 when s0 is 0
    // while the others go round) reads a thread whose v105 the v_movs never wrote. Its s88
    // then never changes, and unless that stale number has one bit set the loop goes to the
    // iteration limit and the wave leaves the program before its stores at 0x5774-0x578c.
    // The replacement moves the scalar itself: s_mov_b32 s88, s0 and s88, s6 in place of the
    // two v_movs, and no read at 0x3040. v105 is written again at 0x3054 under the same EXEC
    // before any other read (0x3058; 0x4880 on), so no lane's v105 changes for anything that
    // reads it. On the console the code gives the same s88.
    Code {
        len: 22592,
        fnv: 0x8ea4_3934_218a_8a8f,
        from: 0x3030,
        to: 0x3044,
        every_host: false,
        words: &[
            0xBED8_0300, // 3030 s_mov_b32 s88, s0 (v_mov_b32 v105, s0 in the title's code)
            0xBF82_0002, // 3034 s_branch 2 (to 0x3040, as in the title's code)
            0xBED8_0306, // 3038 s_mov_b32 s88, s6 (v_mov_b32 v105, s6)
            // 303c s_nop 0; 3040 s_nop 0 (v_readfirstlane_b32 s88, v105)
        ],
    },
    // CS_TransmissionVolumetrics 6871d6e4b3ac9a10, the transmission volumetrics for water
    // run over the whole half-size image (8x8 groups, one console wave, group ids x and y
    // from s7 and s8), where CS_TV_Tiled 5dc3b25986622949 runs over a tile list: the title
    // dispatches it directly at ceil(W/8) x ceil(H/8) of the half-size image (140x79 at a
    // render size of 2227x1252). Each lane gathers two depths at 0xc0
    // and 0xc8: table +0x160 (the water depth) and +0x100 (a 1x1 fallback texture in the
    // runs looked at). At 0x100 the lanes whose first gather is all zero branch to 0x108; of them those
    // whose second is all zero too store their defaults at 0x178-0x180 and leave, the rest
    // run the first copy of the body (0x194 to 0x587c); the other lanes, those with water,
    // run the second copy (from 0x5880, EXEC from `s_andn2_b64 exec, s[80:81]`). The two
    // copies are the same code. Each begins as CS_TV_Tiled's tile does: thread 0 alone
    // (`v_or_b32 v20, v1, v0`, `v_cmpx_eq_u32 exec, 0, v20`, EXEC put back from s[14:15]
    // after the store) writes LDS[0] = 0 and LDS[4] = -1 (`ds_write2_b32`, 0x1cc and
    // 0x58c4), the identities of the `ds_min_u32` into LDS[4] (0x3c0, 0x5ac0) and the
    // `ds_max_u32` into LDS[0] (0x414, 0x5b18), and the `ds_read2_b32` (0x4b4, 0x5ba8)
    // reads both back to pick the group's min and max lanes. Nothing else touches LDS.
    //
    // A group whose thread 0 is a dry pixel and whose other lanes are water runs the second
    // copy with nothing having written the two words: the min, the max and the lanes picked
    // come from undefined memory, and the group's texels of the transmission data are
    // wrong (CS_Transmission cad2edef5ecea3ba then finds no weight at its taps and writes
    // black 16x16 blocks of render pixels along the waterline). The replacement is each
    // `v_cmpx`, as for CS_TV_Tiled: every lane of the copy writes the same two constants
    // to the same two dwords before its `ds_min`/`ds_max`, since EXEC at those is a part of
    // EXEC at the store. The first copy has no lanes where the second gather reads a zero
    // texture, so no group runs both copies and inherits words from the other; where thread
    // 0 runs the copy the words are those it wrote before. v19 and v20 are written again
    // before any read (0x1d8 and 0x1e0; 0x5934 and 0x5a88), the `v_cmpx` writes no other
    // register, and nothing between it and the EXEC restore reads EXEC but the store.
    Code {
        len: 44800,
        fnv: 0x19f9_5310_bb6c_3a94,
        from: 0x1c0,
        to: 0x1c4,
        every_host: true,
        words: &[
            0xBF80_0000, // 1c0 s_nop 0 (v_cmpx_eq_u32 exec, 0, v20 in the title's code)
        ],
    },
    // CS_TransmissionVolumetrics 6871d6e4b3ac9a10 again: the second copy's thread 0 store.
    Code {
        len: 44800,
        fnv: 0x19f9_5310_bb6c_3a94,
        from: 0x58b8,
        to: 0x58bc,
        every_host: true,
        words: &[
            0xBF80_0000, // 58b8 s_nop 0 (v_cmpx_eq_u32 exec, 0, v20 in the title's code)
        ],
    },
    // CS_TransmissionVolumetrics_VolumePortalsOnly a10179ab7eda0dc3: the same program with
    // the same two copies and the same words (first copy `v_cmpx_eq_u32 exec, 0, v19` at
    // 0x1c0 before the `ds_write2_b32` at 0x1cc, v19 and v20 written again at 0x1e0 and
    // 0x1e8; second copy from 0x5714, the `v_cmpx` at 0x5728 before the store at 0x5734, v19
    // and v20 written again at 0x5748 and 0x57b8). The replacement is each `v_cmpx`, for the
    // same reason.
    Code {
        len: 44032,
        fnv: 0x3167_8bb5_96b1_579e,
        from: 0x1c0,
        to: 0x1c4,
        every_host: true,
        words: &[
            0xBF80_0000, // 1c0 s_nop 0 (v_cmpx_eq_u32 exec, 0, v19 in the title's code)
        ],
    },
    Code {
        len: 44032,
        fnv: 0x3167_8bb5_96b1_579e,
        from: 0x5728,
        to: 0x572c,
        every_host: true,
        words: &[
            0xBF80_0000, // 5728 s_nop 0 (v_cmpx_eq_u32 exec, 0, v19 in the title's code)
        ],
    },
    // VS_WaterResolveTiled_Variant 24abbd85477b8da6, the vertex program of the four water surface
    // draws (PS_ResolveDeferred_0..3): six vertices for each 128x128 block of the screen, the
    // block the vertex number / 6, two triangles that cover it. The corner comes from bits 1
    // and 0 of the vertex number, after `v_cndmask_b32 v0, v0, v7, vcc` at 0x1d8 adds 2 to it
    // (v7 = v0 + 2 at 0x1a4) for the vertices whose place in the block, v3 = v0 - 6 * block at
    // 0x1c8, is above 2 (`v_cmp_lt_u32 vcc, 2, v3` at 0x1cc): places 0..5 take the corners of
    // vertex numbers 0, 1, 2, 5, 6, 7 of the block's start, and the two triangles cover the
    // block. The translation rebuilds vcc at 0x1cc from the mask tests whose results vcc held
    // before (a chain of i1 selects over the block masks' bits and the user data flags, which
    // reduces to the compare wherever a lane reaches it), and the host runs it as if the compare
    // were false: in PIX's vertex outputs of a capture (frame at 2304x1296, the first of the four
    // draws, 1188 vertices) places 3..5 take the corners of numbers 3, 4, 5, the second triangle
    // of each block crosses the first, and half-blocks along a diagonal are never covered: the
    // water's stencil and colour have diamond and rectangle holes there.
    //
    // The replacement computes the same number without vcc: v3 = ((place + 1) >> 1) & 2 (2 for
    // places 3, 4, 5, 0 for 0, 1, 2) added to v0, with 6 * block as one `v_mul_u32_u24` (the
    // block is below 2^24) in place of the shift and `v_lshl_add_u32`, so that the stretch keeps
    // its length. The other instructions are the title's, in its order but the block product
    // before the second `v_rcp_f32` that reuses v4. vcc and v7 are read nowhere after 0x1d8, and
    // v3 and v4 are written again before any other read (0x1dc and 0x1d0).
    Code {
        len: 704,
        fnv: 0x38bf_6bf8_a176_2414,
        from: 0x1a4,
        to: 0x1dc,
        every_host: true,
        words: &[
            0x7E0A_540F, // 1a4 v_rcp_f32 v5, s15 (the title's at 0x1a8)
            0x7E02_0D01, // 1a8 v_cvt_f32_u32 v1, v1 (0x1ac)
            0x7E04_0D02, // 1ac v_cvt_f32_u32 v2, v2 (0x1b0)
            0x2C06_0682, // 1b0 v_lshrrev_b32 v3, 2, v3 (0x1b4): the block
            0x1608_0686, // 1b4 v_mul_u32_u24 v4, 6, v3 (0x1b8 and 0x1bc: 6 * block)
            0x4C06_0900, // 1b8 v_sub_nc_u32 v3, v0, v4 (0x1c8: the place in the block)
            0x7E08_540E, // 1bc v_rcp_f32 v4, s14 (0x1c4)
            0x4A06_0681, // 1c0 v_add_nc_u32 v3, 1, v3
            0x2C06_0681, // 1c4 v_lshrrev_b32 v3, 1, v3
            0x3606_0682, // 1c8 v_and_b32 v3, 2, v3
            0x4A00_0700, // 1cc v_add_nc_u32 v0, v0, v3 (0x1d8, without vcc and v7)
            0x0E08_08FF, // 1d0 v_mul_legacy_f32 v4, lit(0x43800000), v4 (0x1d0)
            0x4380_0000, // 1d4
            // 1d8 s_nop 0
        ],
    },

    // Inspected TL_PS material variants with the same 17-dword mask read.
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 17024, fnv: 0xeeef36bbfdc2be68, from: 0x1d94, to: 0x1dd8, every_host: true, words: &local_mask_words(68, 71, 72, 73) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 18176, fnv: 0x8bc04b47744a88c5, from: 0x1e14, to: 0x1e58, every_host: true, words: &local_mask_words(72, 73, 76, 77) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 18304, fnv: 0x9250fca21b9594d4, from: 0x230c, to: 0x2350, every_host: true, words: &local_mask_words(93, 100, 101, 102) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 18560, fnv: 0x29e60ae3a3d798ba, from: 0x1efc, to: 0x1f40, every_host: true, words: &local_mask_words(75, 76, 77, 79) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 18688, fnv: 0xa5e2f621ae47113a, from: 0x1ddc, to: 0x1e20, every_host: true, words: &local_mask_words(70, 71, 74, 75) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 19072, fnv: 0x1a951e65487620f1, from: 0x209c, to: 0x20e0, every_host: true, words: &local_mask_words(89, 90, 91, 93) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 19136, fnv: 0x2596e9cd35933d04, from: 0x1f2c, to: 0x1f70, every_host: true, words: &local_mask_words(77, 78, 80, 81) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 19456, fnv: 0xd99064fc650eb70f, from: 0x1eac, to: 0x1ef0, every_host: true, words: &local_mask_words(75, 76, 77, 78) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 19520, fnv: 0x1ed4402a6bf28fff, from: 0x20cc, to: 0x2110, every_host: true, words: &local_mask_words(86, 87, 88, 92) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 19584, fnv: 0x71f9e0e6e58179a4, from: 0x2034, to: 0x2078, every_host: true, words: &local_mask_words(80, 81, 82, 83) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 19840, fnv: 0xd9a6276d971a0284, from: 0x202c, to: 0x2070, every_host: true, words: &local_mask_words(79, 82, 87, 88) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 20096, fnv: 0x5047632c1d60149c, from: 0x2544, to: 0x2588, every_host: true, words: &local_mask_words(101, 105, 106, 107) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 20096, fnv: 0x963ff6595ae43b1b, from: 0x21b4, to: 0x21f8, every_host: true, words: &local_mask_words(81, 83, 84, 85) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 20160, fnv: 0x0d865977adbcb475, from: 0x22e4, to: 0x2328, every_host: true, words: &local_mask_words(103, 104, 105, 108) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 20160, fnv: 0xab0bc80f7932b6a0, from: 0x25a4, to: 0x25e8, every_host: true, words: &local_mask_words(103, 110, 111, 113) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 20224, fnv: 0xfa23eef901709f9f, from: 0x21fc, to: 0x2240, every_host: true, words: &local_mask_words(82, 83, 85, 86) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 20352, fnv: 0x4d0e7a7b58eb2120, from: 0x2aa4, to: 0x2ae8, every_host: true, words: &local_mask_words(68, 71, 72, 73) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 20736, fnv: 0xad91cff647f89cda, from: 0x215c, to: 0x21a0, every_host: true, words: &local_mask_words(90, 91, 92, 96) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 20864, fnv: 0x3de9b1ef760615ea, from: 0x1ec4, to: 0x1f08, every_host: true, words: &local_mask_words(73, 74, 78, 79) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 20928, fnv: 0xaa9011846b3bc20e, from: 0x1fc4, to: 0x2008, every_host: true, words: &local_mask_words(82, 83, 86, 88) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 20928, fnv: 0xf7e268a291c01c72, from: 0x1e44, to: 0x1e88, every_host: true, words: &local_mask_words(79, 80, 81, 83) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 21248, fnv: 0xe4d818095dc67b7d, from: 0x2254, to: 0x2298, every_host: true, words: &local_mask_words(81, 83, 85, 86) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 21312, fnv: 0xe7a356a3b9a3dfae, from: 0x229c, to: 0x22e0, every_host: true, words: &local_mask_words(86, 87, 90, 91) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 21376, fnv: 0xa9b365a742685fee, from: 0x25cc, to: 0x2610, every_host: true, words: &local_mask_words(85, 91, 93, 94) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 21440, fnv: 0x9647c0449d4f274a, from: 0x286c, to: 0x28b0, every_host: true, words: &local_mask_words(68, 71, 74, 75) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 21440, fnv: 0xf3949ba127773d57, from: 0x261c, to: 0x2660, every_host: true, words: &local_mask_words(98, 100, 101, 102) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 21632, fnv: 0xd3b5b8bdc288ebaa, from: 0x2bbc, to: 0x2c00, every_host: true, words: &local_mask_words(72, 73, 76, 77) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 21696, fnv: 0x1a2842f6994092e1, from: 0x2234, to: 0x2278, every_host: true, words: &local_mask_words(85, 87, 88, 89) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 21696, fnv: 0xf094ea7e7f228e36, from: 0x239c, to: 0x23e0, every_host: true, words: &local_mask_words(87, 88, 92, 93) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 21760, fnv: 0xe1e05e40559b7683, from: 0x309c, to: 0x30e0, every_host: true, words: &local_mask_words(93, 100, 101, 102) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 21824, fnv: 0x485f490bd45102f7, from: 0x2794, to: 0x27d8, every_host: true, words: &local_mask_words(100, 105, 106, 108) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 22080, fnv: 0x8ac79d217069565d, from: 0x2cb4, to: 0x2cf8, every_host: true, words: &local_mask_words(75, 76, 77, 79) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 22144, fnv: 0x2d36b6a00f3ba473, from: 0x24f4, to: 0x2538, every_host: true, words: &local_mask_words(100, 101, 102, 106) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 22144, fnv: 0x47552cdb61b9ab79, from: 0x1ffc, to: 0x2040, every_host: true, words: &local_mask_words(75, 78, 83, 84) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 22272, fnv: 0x1cbe1e18f5a0fcda, from: 0x23b4, to: 0x23f8, every_host: true, words: &local_mask_words(91, 92, 94, 95) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 22272, fnv: 0x4fe51f67b5ead755, from: 0x2bd4, to: 0x2c18, every_host: true, words: &local_mask_words(70, 71, 74, 75) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 22656, fnv: 0x1d45b32930c89021, from: 0x28ec, to: 0x2930, every_host: true, words: &local_mask_words(71, 74, 78, 79) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 22656, fnv: 0x414391764bd69249, from: 0x257c, to: 0x25c0, every_host: true, words: &local_mask_words(100, 101, 101, 104) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 22656, fnv: 0xb189702082e0aa55, from: 0x2ec4, to: 0x2f08, every_host: true, words: &local_mask_words(89, 90, 91, 93) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 22720, fnv: 0xedb103dc43b25042, from: 0x2494, to: 0x24d8, every_host: true, words: &local_mask_words(94, 95, 97, 98) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 22912, fnv: 0xd7d16189efb9ae2d, from: 0x2e14, to: 0x2e58, every_host: true, words: &local_mask_words(97, 103, 104, 105) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 23040, fnv: 0x25b4d4bfef4c8a0e, from: 0x2e94, to: 0x2ed8, every_host: true, words: &local_mask_words(77, 78, 80, 81) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 23040, fnv: 0xaac842ae83dfacfd, from: 0x2424, to: 0x2468, every_host: true, words: &local_mask_words(91, 94, 98, 99) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 23168, fnv: 0x134cd8918d037ae2, from: 0x275c, to: 0x27a0, every_host: true, words: &local_mask_words(116, 118, 118, 121) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 23168, fnv: 0x3268a92bca690772, from: 0x2a24, to: 0x2a68, every_host: true, words: &local_mask_words(75, 76, 77, 78) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 23296, fnv: 0xb09bb81a60b553d0, from: 0x28bc, to: 0x2900, every_host: true, words: &local_mask_words(70, 74, 77, 78) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 23360, fnv: 0x1e51aabb587fbc53, from: 0x264c, to: 0x2690, every_host: true, words: &local_mask_words(93, 94, 99, 100) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 23360, fnv: 0xf62d50e6e29634de, from: 0x2fec, to: 0x3030, every_host: true, words: &local_mask_words(86, 87, 88, 92) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 23488, fnv: 0x3049a7540aedeb37, from: 0x2e5c, to: 0x2ea0, every_host: true, words: &local_mask_words(75, 76, 77, 78) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 23552, fnv: 0x1c8e5b34b4af6eda, from: 0x2fdc, to: 0x3020, every_host: true, words: &local_mask_words(80, 81, 82, 83) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 23552, fnv: 0xa7faf77f079ac446, from: 0x215c, to: 0x21a0, every_host: true, words: &local_mask_words(85, 89, 90, 91) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 23552, fnv: 0xbd08996b1d93dfc1, from: 0x2324, to: 0x2368, every_host: true, words: &local_mask_words(85, 87, 89, 90) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 23616, fnv: 0x105fd93d0d443d0a, from: 0x32f4, to: 0x3338, every_host: true, words: &local_mask_words(101, 105, 106, 107) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 23616, fnv: 0x828d1e92d80cfea5, from: 0x2ba4, to: 0x2be8, every_host: true, words: &local_mask_words(89, 90, 91, 92) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 23616, fnv: 0xc66556ce47f13ac2, from: 0x3334, to: 0x3378, every_host: true, words: &local_mask_words(103, 110, 111, 113) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 23616, fnv: 0xdb3c896eef615443, from: 0x2a1c, to: 0x2a60, every_host: true, words: &local_mask_words(76, 79, 82, 84) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 23808, fnv: 0x187fb3a14fc98d33, from: 0x25e4, to: 0x2628, every_host: true, words: &local_mask_words(101, 102, 102, 106) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 23872, fnv: 0x0c4261c82e0fc0aa, from: 0x2adc, to: 0x2b20, every_host: true, words: &local_mask_words(79, 81, 85, 87) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 23872, fnv: 0x597bdfc7afd64943, from: 0x2354, to: 0x2398, every_host: true, words: &local_mask_words(88, 89, 90, 91) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 24000, fnv: 0xad9ff60956e553ce, from: 0x22b4, to: 0x22f8, every_host: true, words: &local_mask_words(90, 91, 92, 96) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 24064, fnv: 0x54c6f0d8e4e8fd3c, from: 0x2994, to: 0x29d8, every_host: true, words: &local_mask_words(74, 75, 76, 77) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 24064, fnv: 0xa20054f7a49e1623, from: 0x2424, to: 0x2468, every_host: true, words: &local_mask_words(97, 98, 99, 100) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 24064, fnv: 0xa2f5f45ce2adbbc4, from: 0x3134, to: 0x3178, every_host: true, words: &local_mask_words(82, 83, 85, 86) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 24064, fnv: 0xec96a6edb13aefd3, from: 0x2164, to: 0x21a8, every_host: true, words: &local_mask_words(84, 89, 90, 91) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 24128, fnv: 0x11568410e684bfa0, from: 0x326c, to: 0x32b0, every_host: true, words: &local_mask_words(103, 104, 105, 108) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 24128, fnv: 0x8879d4d106172271, from: 0x2bdc, to: 0x2c20, every_host: true, words: &local_mask_words(86, 90, 93, 95) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 24320, fnv: 0xded5d6412c14de21, from: 0x26c4, to: 0x2708, every_host: true, words: &local_mask_words(92, 93, 94, 99) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 24384, fnv: 0xc395ce5008da32d6, from: 0x3264, to: 0x32a8, every_host: true, words: &local_mask_words(81, 83, 84, 85) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 24448, fnv: 0x3053d862dab6d881, from: 0x2c5c, to: 0x2ca0, every_host: true, words: &local_mask_words(82, 83, 84, 85) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 24448, fnv: 0x382b6a2417634b33, from: 0x29fc, to: 0x2a40, every_host: true, words: &local_mask_words(104, 107, 108, 109) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 24448, fnv: 0xe2057a02d5c413f1, from: 0x2bf4, to: 0x2c38, every_host: true, words: &local_mask_words(79, 80, 81, 83) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 24512, fnv: 0x35a0ca20a088cb75, from: 0x2b44, to: 0x2b88, every_host: true, words: &local_mask_words(84, 85, 89, 90) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 24576, fnv: 0xd756d4f0768a2197, from: 0x2ab4, to: 0x2af8, every_host: true, words: &local_mask_words(110, 111, 116, 117) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 24640, fnv: 0x47c174bbd1ba3d59, from: 0x2dac, to: 0x2df0, every_host: true, words: &local_mask_words(102, 106, 109, 110) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 24832, fnv: 0x8a5c6a05851b9ef3, from: 0x2bec, to: 0x2c30, every_host: true, words: &local_mask_words(114, 117, 118, 119) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 25088, fnv: 0xf673a3d479b92116, from: 0x3274, to: 0x32b8, every_host: true, words: &local_mask_words(90, 91, 92, 96) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 25152, fnv: 0x1fc4c41e353d18d6, from: 0x2964, to: 0x29a8, every_host: true, words: &local_mask_words(76, 77, 78, 79) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 25280, fnv: 0x32248033576b411d, from: 0x28ec, to: 0x2930, every_host: true, words: &local_mask_words(79, 80, 81, 83) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 25280, fnv: 0x329ab2a5ecddcd64, from: 0x2c3c, to: 0x2c80, every_host: true, words: &local_mask_words(89, 93, 96, 97) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 25280, fnv: 0x8d2ddedeab2a5c55, from: 0x2464, to: 0x24a8, every_host: true, words: &local_mask_words(91, 93, 94, 95) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 25344, fnv: 0x4fb7e79d190ba555, from: 0x325c, to: 0x32a0, every_host: true, words: &local_mask_words(86, 87, 90, 91) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 25408, fnv: 0x2b69b6f2d33a1e02, from: 0x35ec, to: 0x3630, every_host: true, words: &local_mask_words(79, 82, 87, 88) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 25408, fnv: 0x94d28a6754ef08c3, from: 0x359c, to: 0x35e0, every_host: true, words: &local_mask_words(85, 91, 93, 94) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 25472, fnv: 0x3725471ee8f3252b, from: 0x2a9c, to: 0x2ae0, every_host: true, words: &local_mask_words(84, 85, 86, 87) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 25664, fnv: 0x6b1d87240d755a16, from: 0x30a4, to: 0x30e8, every_host: true, words: &local_mask_words(99, 100, 101, 102) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 25664, fnv: 0xb220a87b43254719, from: 0x2cd4, to: 0x2d18, every_host: true, words: &local_mask_words(81, 82, 83, 84) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 25728, fnv: 0xbb9c00a1b5cd87b9, from: 0x335c, to: 0x33a0, every_host: true, words: &local_mask_words(87, 88, 92, 93) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 25792, fnv: 0x2c1ca0fa7235c9d4, from: 0x3234, to: 0x3278, every_host: true, words: &local_mask_words(85, 87, 88, 89) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 25792, fnv: 0xbbafe403b0f50e4e, from: 0x3754, to: 0x3798, every_host: true, words: &local_mask_words(98, 100, 101, 102) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 25856, fnv: 0x84323ef9249bda93, from: 0x2dd4, to: 0x2e18, every_host: true, words: &local_mask_words(131, 132, 135, 136) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 25920, fnv: 0xad7b2ddd32a34960, from: 0x30bc, to: 0x3100, every_host: true, words: &local_mask_words(91, 93, 96, 99) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 26048, fnv: 0x4e81b3035e5970d6, from: 0x351c, to: 0x3560, every_host: true, words: &local_mask_words(81, 83, 85, 86) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 26176, fnv: 0xb6df26d743cdb6cf, from: 0x2f2c, to: 0x2f70, every_host: true, words: &local_mask_words(131, 132, 135, 136) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 26240, fnv: 0x6f04ff825a4781fd, from: 0x3524, to: 0x3568, every_host: true, words: &local_mask_words(100, 101, 102, 106) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 26240, fnv: 0x80a11fa7ebf4deb9, from: 0x38f4, to: 0x3938, every_host: true, words: &local_mask_words(100, 105, 106, 108) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 26304, fnv: 0xe85932623b09112b, from: 0x323c, to: 0x3280, every_host: true, words: &local_mask_words(102, 105, 106, 108) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 26368, fnv: 0xde637d4e4663fc81, from: 0x2ac4, to: 0x2b08, every_host: true, words: &local_mask_words(80, 81, 82, 83) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 26432, fnv: 0x9431cc1cea695686, from: 0x34c4, to: 0x3508, every_host: true, words: &local_mask_words(72, 73, 77, 78) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 26496, fnv: 0xaaf64e6f89d6fc76, from: 0x25d4, to: 0x2618, every_host: true, words: &local_mask_words(97, 98, 98, 107) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 26560, fnv: 0x92c158a0fee62cab, from: 0x3c54, to: 0x3c98, every_host: true, words: &local_mask_words(68, 71, 74, 75) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 26624, fnv: 0x12a77bd3807e2b54, from: 0x35ec, to: 0x3630, every_host: true, words: &local_mask_words(81, 82, 84, 87) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 26752, fnv: 0xfacd893c75a68203, from: 0x3534, to: 0x3578, every_host: true, words: &local_mask_words(91, 92, 94, 95) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 27008, fnv: 0x1eb1e8ecffeec638, from: 0x25b4, to: 0x25f8, every_host: true, words: &local_mask_words(97, 98, 98, 104) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 27072, fnv: 0x741745b2c91a8dd2, from: 0x36ac, to: 0x36f0, every_host: true, words: &local_mask_words(100, 101, 101, 104) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 27264, fnv: 0x9e47c0c2718b297d, from: 0x364c, to: 0x3690, every_host: true, words: &local_mask_words(94, 95, 97, 98) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 27392, fnv: 0x9eee9588a8a3fa70, from: 0x313c, to: 0x3180, every_host: true, words: &local_mask_words(83, 86, 90, 91) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 27712, fnv: 0x32784e232f7ca56c, from: 0x38fc, to: 0x3940, every_host: true, words: &local_mask_words(116, 118, 118, 121) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 27904, fnv: 0xe1e5b920576d194a, from: 0x3d7c, to: 0x3dc0, every_host: true, words: &local_mask_words(71, 74, 78, 79) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 27968, fnv: 0x456d2cf64c23458f, from: 0x324c, to: 0x3290, every_host: true, words: &local_mask_words(90, 91, 92, 96) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 27968, fnv: 0x6bfe1097ddcf2d2a, from: 0x2c34, to: 0x2c78, every_host: true, words: &local_mask_words(89, 95, 96, 97) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 28096, fnv: 0xef7e8a8226c89f21, from: 0x426c, to: 0x42b0, every_host: true, words: &local_mask_words(97, 103, 104, 105) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 28160, fnv: 0x47bcf1a10696291f, from: 0x3914, to: 0x3958, every_host: true, words: &local_mask_words(93, 94, 99, 100) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 28224, fnv: 0xd36d6594fa82659a, from: 0x37a4, to: 0x37e8, every_host: true, words: &local_mask_words(75, 78, 83, 84) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 28416, fnv: 0xa4bdd1f76a033537, from: 0x2c0c, to: 0x2c50, every_host: true, words: &local_mask_words(86, 92, 93, 94) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 28480, fnv: 0x780fe5e80f541d9e, from: 0x3194, to: 0x31d8, every_host: true, words: &local_mask_words(87, 90, 94, 95) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 28480, fnv: 0xf768e7b0c5606353, from: 0x3ebc, to: 0x3f00, every_host: true, words: &local_mask_words(75, 76, 77, 78) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 28544, fnv: 0x383339d8c512e044, from: 0x36ac, to: 0x36f0, every_host: true, words: &local_mask_words(85, 87, 88, 89) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 28608, fnv: 0xa2c9b892a387f84d, from: 0x3d84, to: 0x3dc8, every_host: true, words: &local_mask_words(70, 74, 77, 78) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 28672, fnv: 0x33d3a6b6e0412214, from: 0x38ec, to: 0x3930, every_host: true, words: &local_mask_words(101, 102, 102, 106) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 28928, fnv: 0x5211ad35a9011e45, from: 0x2f64, to: 0x2fa8, every_host: true, words: &local_mask_words(133, 134, 138, 139) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 28992, fnv: 0x7d192e0836f775fc, from: 0x3be4, to: 0x3c28, every_host: true, words: &local_mask_words(104, 107, 108, 109) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 29056, fnv: 0xa7bea7d10180d1a4, from: 0x40bc, to: 0x4100, every_host: true, words: &local_mask_words(89, 90, 91, 92) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 29120, fnv: 0x10a194453e30e1be, from: 0x3c74, to: 0x3cb8, every_host: true, words: &local_mask_words(94, 97, 101, 102) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 29248, fnv: 0x2eaf53b66d4f1e52, from: 0x30b4, to: 0x30f8, every_host: true, words: &local_mask_words(133, 134, 138, 139) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 29312, fnv: 0xd9b89a60cc19cb48, from: 0x405c, to: 0x40a0, every_host: true, words: &local_mask_words(76, 79, 82, 84) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 29504, fnv: 0x2fb25a01775b7455, from: 0x3dec, to: 0x3e30, every_host: true, words: &local_mask_words(110, 111, 116, 117) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 29568, fnv: 0xf8c3eb1be412c75e, from: 0x329c, to: 0x32e0, every_host: true, words: &local_mask_words(93, 96, 97, 98) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 29632, fnv: 0x4c8464eef2982587, from: 0x415c, to: 0x41a0, every_host: true, words: &local_mask_words(79, 81, 85, 87) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 29696, fnv: 0xac7cb81a1c3a3948, from: 0x3b9c, to: 0x3be0, every_host: true, words: &local_mask_words(92, 93, 94, 99) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 29760, fnv: 0xf9f1dfe0cd49f0b7, from: 0x41d4, to: 0x4218, every_host: true, words: &local_mask_words(86, 90, 93, 95) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 29824, fnv: 0x6950430733a5c6ec, from: 0x3f8c, to: 0x3fd0, every_host: true, words: &local_mask_words(114, 117, 118, 119) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 29824, fnv: 0x74ea7b037b61b673, from: 0x3454, to: 0x3498, every_host: true, words: &local_mask_words(101, 102, 102, 105) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 29888, fnv: 0x63c7671957ee7d48, from: 0x4034, to: 0x4078, every_host: true, words: &local_mask_words(74, 75, 76, 77) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 30016, fnv: 0x076555ec0e371d6d, from: 0x3b5c, to: 0x3ba0, every_host: true, words: &local_mask_words(87, 88, 89, 90) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 30016, fnv: 0x59f2f09bae87f744, from: 0x33ec, to: 0x3430, every_host: true, words: &local_mask_words(107, 110, 111, 112) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 30016, fnv: 0x6983c7b4602673e5, from: 0x2ffc, to: 0x3040, every_host: true, words: &local_mask_words(77, 84, 85, 86) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 30080, fnv: 0xc441e0906ffa5451, from: 0x335c, to: 0x33a0, every_host: true, words: &local_mask_words(95, 104, 105, 106) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 30208, fnv: 0x0de14b48e4b22184, from: 0x30ac, to: 0x30f0, every_host: true, words: &local_mask_words(77, 84, 85, 86) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 30208, fnv: 0x79e3c26a0ed6f40d, from: 0x3c3c, to: 0x3c80, every_host: true, words: &local_mask_words(96, 97, 98, 99) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 30272, fnv: 0x5ccb886fb3403b6d, from: 0x310c, to: 0x3150, every_host: true, words: &local_mask_words(83, 90, 91, 92) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 30336, fnv: 0x190aa831b837a458, from: 0x4424, to: 0x4468, every_host: true, words: &local_mask_words(102, 106, 109, 110) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 30400, fnv: 0x95310a9615813b95, from: 0x38d4, to: 0x3918, every_host: true, words: &local_mask_words(134, 135, 136, 137) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 30464, fnv: 0x1270e7fbfe5c3e29, from: 0x4404, to: 0x4448, every_host: true, words: &local_mask_words(82, 83, 84, 85) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 30592, fnv: 0x395f05843220036c, from: 0x3684, to: 0x36c8, every_host: true, words: &local_mask_words(118, 119, 119, 122) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 30592, fnv: 0xefd335540ce2bc73, from: 0x3d8c, to: 0x3dd0, every_host: true, words: &local_mask_words(79, 80, 81, 83) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 30848, fnv: 0xd5925f5370c9eea5, from: 0x322c, to: 0x3270, every_host: true, words: &local_mask_words(79, 86, 87, 88) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 31040, fnv: 0x68d105468c99b13d, from: 0x32cc, to: 0x3310, every_host: true, words: &local_mask_words(79, 86, 87, 88) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 31040, fnv: 0x6b9b15363ee85e82, from: 0x34b4, to: 0x34f8, every_host: true, words: &local_mask_words(105, 106, 106, 109) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 31040, fnv: 0xdd3e3ccd230122ab, from: 0x35ac, to: 0x35f0, every_host: true, words: &local_mask_words(101, 104, 105, 106) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 31168, fnv: 0x3ec3550f3016dbba, from: 0x336c, to: 0x33b0, every_host: true, words: &local_mask_words(85, 92, 93, 94) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 31168, fnv: 0xb64542ad6fd0dcc4, from: 0x42bc, to: 0x4300, every_host: true, words: &local_mask_words(131, 132, 135, 136) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 31424, fnv: 0xfe8e32eeb35e3a89, from: 0x3214, to: 0x3258, every_host: true, words: &local_mask_words(92, 97, 98, 99) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 31488, fnv: 0x4d8e0c4d6d560dca, from: 0x4454, to: 0x4498, every_host: true, words: &local_mask_words(89, 93, 96, 97) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 31552, fnv: 0x73ac64b62816c15c, from: 0x4414, to: 0x4458, every_host: true, words: &local_mask_words(131, 132, 135, 136) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 31552, fnv: 0xd27c1ced50827ce4, from: 0x321c, to: 0x3260, every_host: true, words: &local_mask_words(92, 100, 101, 102) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 31616, fnv: 0xb02cdbb7cfabcaf5, from: 0x412c, to: 0x4170, every_host: true, words: &local_mask_words(85, 89, 90, 92) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 31744, fnv: 0x64091e46379b2f7d, from: 0x478c, to: 0x47d0, every_host: true, words: &local_mask_words(91, 93, 96, 99) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 31808, fnv: 0xc1bd79d0febeacef, from: 0x47dc, to: 0x4820, every_host: true, words: &local_mask_words(84, 85, 89, 90) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 31808, fnv: 0xe62539a71d1ba490, from: 0x48bc, to: 0x4900, every_host: true, words: &local_mask_words(99, 100, 101, 102) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 31872, fnv: 0x2e935ed190502b25, from: 0x31d4, to: 0x3218, every_host: true, words: &local_mask_words(97, 100, 101, 102) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 31872, fnv: 0xb6f3e5feb1792249, from: 0x3334, to: 0x3378, every_host: true, words: &local_mask_words(101, 109, 110, 111) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 31872, fnv: 0xbf9bb20fee2ad7ca, from: 0x3e3c, to: 0x3e80, every_host: true, words: &local_mask_words(91, 93, 94, 95) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 32128, fnv: 0x709f2db6c5c4b82d, from: 0x3344, to: 0x3388, every_host: true, words: &local_mask_words(84, 90, 91, 92) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 32192, fnv: 0x1162269ec841ef67, from: 0x332c, to: 0x3370, every_host: true, words: &local_mask_words(92, 98, 99, 100) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 32192, fnv: 0x6b29df66cd7be50d, from: 0x4134, to: 0x4178, every_host: true, words: &local_mask_words(84, 89, 90, 91) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 32256, fnv: 0x70da9d6c4338ccf7, from: 0x3644, to: 0x3688, every_host: true, words: &local_mask_words(99, 104, 105, 106) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 32256, fnv: 0x80be1bff5c1fd7a4, from: 0x468c, to: 0x46d0, every_host: true, words: &local_mask_words(81, 82, 83, 84) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 32320, fnv: 0xda42da462276f12d, from: 0x39e4, to: 0x3a28, every_host: true, words: &local_mask_words(118, 121, 122, 123) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 32448, fnv: 0x37b2ef8c68d4266c, from: 0x343c, to: 0x3480, every_host: true, words: &local_mask_words(90, 96, 97, 98) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 32512, fnv: 0xbd98ba446515eff4, from: 0x4a8c, to: 0x4ad0, every_host: true, words: &local_mask_words(102, 105, 106, 108) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 32640, fnv: 0x9ce088e47b3b07dc, from: 0x468c, to: 0x46d0, every_host: true, words: &local_mask_words(75, 76, 77, 78) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 32896, fnv: 0xa902f97247ff12d7, from: 0x34bc, to: 0x3500, every_host: true, words: &local_mask_words(96, 97, 97, 105) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 32960, fnv: 0xdf91239bde184d5f, from: 0x47a4, to: 0x47e8, every_host: true, words: &local_mask_words(84, 85, 86, 87) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 33024, fnv: 0x7ec76ffc96b6f478, from: 0x3564, to: 0x35a8, every_host: true, words: &local_mask_words(96, 97, 97, 105) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 33088, fnv: 0x743bb907351f0918, from: 0x3bc4, to: 0x3c08, every_host: true, words: &local_mask_words(123, 124, 127, 128) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 33216, fnv: 0x01fced9e9a38cb06, from: 0x360c, to: 0x3650, every_host: true, words: &local_mask_words(102, 103, 103, 111) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 33472, fnv: 0x994d695414c47f7a, from: 0x3a54, to: 0x3a98, every_host: true, words: &local_mask_words(136, 137, 138, 139) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 33856, fnv: 0x43f281dab2e6bfb8, from: 0x34f4, to: 0x3538, every_host: true, words: &local_mask_words(103, 104, 104, 109) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 34176, fnv: 0x6a7b3e877eec9d51, from: 0x495c, to: 0x49a0, every_host: true, words: &local_mask_words(80, 81, 82, 83) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 34432, fnv: 0x717959f260959bb4, from: 0x34cc, to: 0x3510, every_host: true, words: &local_mask_words(100, 101, 101, 106) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 34560, fnv: 0xe05a45d589190e1e, from: 0x4d3c, to: 0x4d80, every_host: true, words: &local_mask_words(83, 86, 90, 91) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 34624, fnv: 0x46133c998857a85b, from: 0x3b24, to: 0x3b68, every_host: true, words: &local_mask_words(79, 88, 89, 90) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 34816, fnv: 0x2f065d63a324bd02, from: 0x4684, to: 0x46c8, every_host: true, words: &local_mask_words(133, 134, 138, 139) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 35136, fnv: 0x0af5913e8a04d5a8, from: 0x47cc, to: 0x4810, every_host: true, words: &local_mask_words(133, 134, 138, 139) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 35136, fnv: 0x2645416a37bfe39b, from: 0x4784, to: 0x47c8, every_host: true, words: &local_mask_words(97, 98, 98, 107) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 35264, fnv: 0xc358c1152720b333, from: 0x3cec, to: 0x3d30, every_host: true, words: &local_mask_words(81, 90, 91, 92) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 35712, fnv: 0xe3368fa1362382b1, from: 0x47a4, to: 0x47e8, every_host: true, words: &local_mask_words(97, 98, 98, 104) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 35840, fnv: 0x03af72de8495ec5d, from: 0x4e34, to: 0x4e78, every_host: true, words: &local_mask_words(87, 90, 94, 95) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 36608, fnv: 0xff25bfbc43fcacf4, from: 0x3d9c, to: 0x3de0, every_host: true, words: &local_mask_words(86, 94, 95, 96) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 37184, fnv: 0x0107b9e0d8047db2, from: 0x507c, to: 0x50c0, every_host: true, words: &local_mask_words(93, 96, 97, 98) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 37440, fnv: 0x0e30f238821db410, from: 0x521c, to: 0x5260, every_host: true, words: &local_mask_words(101, 102, 102, 105) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 37504, fnv: 0xb64b4160ca87d35d, from: 0x3fb4, to: 0x3ff8, every_host: true, words: &local_mask_words(98, 99, 99, 109) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 37504, fnv: 0xf76117ed4220109d, from: 0x54bc, to: 0x5500, every_host: true, words: &local_mask_words(134, 135, 136, 137) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 37824, fnv: 0x71a24a953f6032ec, from: 0x526c, to: 0x52b0, every_host: true, words: &local_mask_words(107, 110, 111, 112) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 37824, fnv: 0xa213ee70d89378a7, from: 0x52d4, to: 0x5318, every_host: true, words: &local_mask_words(89, 95, 96, 97) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 38336, fnv: 0x1da7f1bcd5302315, from: 0x54e4, to: 0x5528, every_host: true, words: &local_mask_words(118, 119, 119, 122) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 38336, fnv: 0x3627b3c487bd896e, from: 0x52dc, to: 0x5320, every_host: true, words: &local_mask_words(86, 92, 93, 94) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 39168, fnv: 0x4c2c2190497c2b0a, from: 0x547c, to: 0x54c0, every_host: true, words: &local_mask_words(105, 106, 106, 109) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 39424, fnv: 0xca464f69d88383f2, from: 0x5694, to: 0x56d8, every_host: true, words: &local_mask_words(101, 104, 105, 106) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 39424, fnv: 0xd284f78078e19a6c, from: 0x57ec, to: 0x5830, every_host: true, words: &local_mask_words(95, 104, 105, 106) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 39488, fnv: 0xd6d169c6b5f10c52, from: 0x4fc4, to: 0x5008, every_host: true, words: &local_mask_words(97, 100, 101, 102) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 40000, fnv: 0x842b24147d469019, from: 0x53bc, to: 0x5400, every_host: true, words: &local_mask_words(92, 97, 98, 99) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 40128, fnv: 0x177d22efd8a88818, from: 0x5784, to: 0x57c8, every_host: true, words: &local_mask_words(77, 84, 85, 86) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 40320, fnv: 0x0e134c9ee18b8b6c, from: 0x582c, to: 0x5870, every_host: true, words: &local_mask_words(77, 84, 85, 86) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 40384, fnv: 0xb06d0b64a93c6224, from: 0x58ac, to: 0x58f0, every_host: true, words: &local_mask_words(83, 90, 91, 92) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 40896, fnv: 0x5341b49c2ce0b7f0, from: 0x5b7c, to: 0x5bc0, every_host: true, words: &local_mask_words(118, 121, 122, 123) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 40896, fnv: 0x82b7d3fc4393fc53, from: 0x48dc, to: 0x4920, every_host: true, words: &local_mask_words(157, 158, 158, 159) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 41024, fnv: 0xc069974734bcd39e, from: 0x59b4, to: 0x59f8, every_host: true, words: &local_mask_words(79, 86, 87, 88) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 41088, fnv: 0x13392c78652fb334, from: 0x5844, to: 0x5888, every_host: true, words: &local_mask_words(136, 137, 138, 139) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 41152, fnv: 0xc937aaa4c09c1df7, from: 0x5a54, to: 0x5a98, every_host: true, words: &local_mask_words(79, 86, 87, 88) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 41152, fnv: 0xe948b799550ff7f2, from: 0x593c, to: 0x5980, every_host: true, words: &local_mask_words(99, 104, 105, 106) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 41280, fnv: 0xd70ab536454d5225, from: 0x5b04, to: 0x5b48, every_host: true, words: &local_mask_words(85, 92, 93, 94) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 41344, fnv: 0x36b9e73c5195dc49, from: 0x586c, to: 0x58b0, every_host: true, words: &local_mask_words(91, 99, 100, 101) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 41664, fnv: 0x300d239be387f4c2, from: 0x5974, to: 0x59b8, every_host: true, words: &local_mask_words(100, 108, 109, 110) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 41728, fnv: 0xf81fde28b58871d9, from: 0x5db4, to: 0x5df8, every_host: true, words: &local_mask_words(123, 124, 127, 128) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 42048, fnv: 0xe448211352e9412f, from: 0x59cc, to: 0x5a10, every_host: true, words: &local_mask_words(92, 98, 99, 100) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 42240, fnv: 0x9c1f18a2ff497871, from: 0x5adc, to: 0x5b20, every_host: true, words: &local_mask_words(84, 90, 91, 92) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 42432, fnv: 0x78dc7c55094bee9b, from: 0x5b6c, to: 0x5bb0, every_host: true, words: &local_mask_words(84, 90, 91, 92) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 42752, fnv: 0xc73b201c68f07d6f, from: 0x5c5c, to: 0x5ca0, every_host: true, words: &local_mask_words(90, 96, 97, 98) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 43520, fnv: 0xc0adb427982b5ba5, from: 0x5e34, to: 0x5e78, every_host: true, words: &local_mask_words(96, 97, 97, 105) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 43648, fnv: 0x1ef41fbf2319e988, from: 0x5edc, to: 0x5f20, every_host: true, words: &local_mask_words(96, 97, 97, 105) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 43840, fnv: 0xfbca78c59ddf2cee, from: 0x5f94, to: 0x5fd8, every_host: true, words: &local_mask_words(102, 103, 103, 111) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 45760, fnv: 0xd37ed0027cbb56c5, from: 0x637c, to: 0x63c0, every_host: true, words: &local_mask_words(103, 104, 104, 109) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 46272, fnv: 0x1facce8aabafac10, from: 0x4ad4, to: 0x4b18, every_host: true, words: &local_mask_words(172, 173, 173, 174) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 46336, fnv: 0x2dc9ce51580f7439, from: 0x636c, to: 0x63b0, every_host: true, words: &local_mask_words(100, 101, 101, 106) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 46464, fnv: 0x68acbaf4efa9464e, from: 0x695c, to: 0x69a0, every_host: true, words: &local_mask_words(79, 88, 89, 90) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 47104, fnv: 0xbacee20fdde43bb1, from: 0x6b0c, to: 0x6b50, every_host: true, words: &local_mask_words(81, 90, 91, 92) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 48704, fnv: 0xbd0bc797af83bed1, from: 0x6cec, to: 0x6d30, every_host: true, words: &local_mask_words(86, 94, 95, 96) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 49792, fnv: 0x31785a68053e57d9, from: 0x6fc4, to: 0x7008, every_host: true, words: &local_mask_words(98, 99, 99, 109) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 51328, fnv: 0x29736addc848dc1e, from: 0x718c, to: 0x71d0, every_host: true, words: &local_mask_words(157, 158, 158, 159) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 58112, fnv: 0xa2ff11720ee549cd, from: 0x78e4, to: 0x7928, every_host: true, words: &local_mask_words(172, 173, 173, 174) },
    // Padded atlas consumers verified by native disassembly and captured
    // lighting bindings (8e7bd6d0b2ecdc6f). Each has one internal branch
    // into the interval and the original join at from + 72.
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 37184, fnv: 0x760f35d42299455c, from: 0x50f0, to: 0x5138, every_host: true, words: &local_mask_words_padded(92, 95, 99, 100) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 29440, fnv: 0x3d5423be2b0d6345, from: 0x32a8, to: 0x32f0, every_host: true, words: &local_mask_words_padded(92, 95, 99, 100) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 25728, fnv: 0x9d5988fdc59f4ada, from: 0x3188, to: 0x31d0, every_host: true, words: &local_mask_words_padded(79, 80, 81, 82) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 21568, fnv: 0xbc50579a7371ffb0, from: 0x2168, to: 0x21b0, every_host: true, words: &local_mask_words_padded(79, 80, 81, 82) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 37696, fnv: 0x358a140cbd743e81, from: 0x5220, to: 0x5268, every_host: true, words: &local_mask_words_padded(95, 98, 102, 103) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 29888, fnv: 0xb34bc11476f3ac2c, from: 0x3398, to: 0x33e0, every_host: true, words: &local_mask_words_padded(95, 98, 102, 103) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 32000, fnv: 0x0df0ce1e646048ec, from: 0x32b8, to: 0x3300, every_host: true, words: &local_mask_words_padded(84, 90, 91, 92) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 28864, fnv: 0xd9aa69a4c8ab8898, from: 0x3af0, to: 0x3b38, every_host: true, words: &local_mask_words_padded(104, 106, 107, 108) },
    #[cfg(feature = "experimental-local-shadow-mask")]
    Code { len: 24256, fnv: 0x487b9ef6405fd61d, from: 0x28e8, to: 0x2930, every_host: true, words: &local_mask_words_padded(104, 106, 107, 108) },
]
}
