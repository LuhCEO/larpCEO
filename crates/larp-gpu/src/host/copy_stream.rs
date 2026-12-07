//! Stream a single run directly when the input already proves its order and disjointness.

/// Destination and source identity, byte offsets, length and accounting class.
pub(super) type Info = (usize, usize, u64, u64, u64, usize);

pub(super) enum Runs {
    Direct(usize),
    Indexed(Vec<Vec<usize>>),
}

// If already in emission order and disjoint, the input itself is the sole run.
// The destination offset must still increase across source changes.
fn linear(n: usize, info: &impl Fn(usize) -> Info) -> bool {
    let mut prev = None;
    for i in 0..n {
        let (dst, src, at, _, len, _) = info(i);
        let Some(end) = at.checked_add(len) else {
            return false;
        };
        if len == 0 || prev.is_some_and(|(d, s, e)| dst < d || (dst == d && (src < s || at < e))) {
            return false;
        }
        prev = Some((dst, src, end));
    }
    n != 0
}

pub(super) fn prepare(
    n: usize,
    info: impl Fn(usize) -> Info,
    fallback: impl FnOnce() -> Vec<Vec<usize>>,
) -> Runs {
    if linear(n, &info) {
        Runs::Direct(n)
    } else {
        Runs::Indexed(fallback())
    }
}

impl Runs {
    pub(super) fn len(&self) -> usize {
        match self {
            Self::Direct(_) => 1,
            Self::Indexed(r) => r.len(),
        }
    }
    pub(super) fn emit(
        &mut self,
        k: usize,
        info: impl Fn(usize) -> Info,
        batch: bool,
        copy: impl FnMut(usize, u64),
    ) {
        match self {
            Self::Direct(n) => send(0..*n, info, batch, copy),
            Self::Indexed(r) => emit(&mut r[k], info, batch, copy),
        }
    }
}

fn emit(
    run: &mut [usize],
    info: impl Fn(usize) -> Info,
    batch: bool,
    copy: impl FnMut(usize, u64),
) {
    if batch && run.len() > 2 {
        run.sort_unstable_by_key(|&i| {
            let c = info(i);
            (c.0, c.1, c.2)
        });
    }
    send(run.iter().copied(), info, batch, copy);
}

// Fold adjacent source and destination spans only within the same barrier
// interval and accounting class. Never read the next descriptor twice.
fn send(
    indices: impl Iterator<Item = usize>,
    info: impl Fn(usize) -> Info,
    batch: bool,
    mut copy: impl FnMut(usize, u64),
) {
    if !batch {
        for i in indices {
            copy(i, info(i).4)
        }
        return;
    }
    let mut it = indices;
    let Some(mut first) = it.next() else { return };
    let mut current = info(first);
    for i in it {
        let next = info(i);
        let (dst, src, at, off, len, class) = current;
        if (dst, src, class) == (next.0, next.1, next.5)
            && at.checked_add(len) == Some(next.2)
            && off.checked_add(len) == Some(next.3)
            && let Some(total) = len.checked_add(next.4)
        {
            current.4 = total;
        } else {
            copy(first, len);
            first = i;
            current = next;
        }
    }
    copy(first, current.4);
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sequence(v: &[Info], fast: bool, batch: bool) -> Vec<Vec<(usize, u64)>> {
        let fallback = || super::super::copy_runs_core(v.len(), |i| (v[i].0, v[i].2, v[i].4));
        let mut p = if fast {
            prepare(v.len(), |i| v[i], fallback)
        } else {
            Runs::Indexed(fallback())
        };
        (0..p.len())
            .map(|k| {
                let mut ops = vec![];
                p.emit(k, |i| v[i], batch, |i, n| ops.push((i, n)));
                ops
            })
            .collect()
    }

    #[test]
    fn direct_only_for_disjoint_writes_in_emission_order() {
        let mut v = vec![
            (1, 1, 0, 0, 4, 0),
            (1, 1, 4, 4, 4, 0),
            (1, 1, 8, 8, 4, 1),
            (2, 1, 0, 0, 4, 0),
        ];
        assert!(linear(v.len(), &|i| v[i]));
        assert_eq!(sequence(&v, true, true), [vec![(0, 8), (2, 4), (3, 4)]]);
        assert_eq!(sequence(&v, true, false), sequence(&v, false, false));
        for bad in [
            (1, 1, 3, 4, 4, 0),
            (1, 0, 4, 4, 4, 0),
            (0, 1, 4, 4, 4, 0),
            (1, 1, 4, 4, 0, 0),
            (1, 1, u64::MAX, 4, 4, 0),
        ] {
            v[1] = bad;
            assert!(!linear(v.len(), &|i| v[i]));
        }
        assert_eq!(prepare(0, |_| unreachable!(), Vec::new).len(), 0);
    }

    #[test]
    fn direct_and_indexed_emission_agree() {
        let mut seed = 391u64;
        for trial in 0..1200 {
            let mut v = vec![];
            for i in 0..trial % 97 {
                seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                let d = (seed >> 60) as usize % 3;
                let pos = match trial % 4 {
                    0 => i * 8,
                    1 => ((seed >> 30) % 4) * 7,
                    2 => 0,
                    _ => (seed >> 31) % 48,
                };
                let len = if trial % 4 == 3 { 1 + seed % 20 } else { 7 };
                v.push((d, 2, pos, i * 32, len, i as usize % 2));
            }
            for batch in [false, true] {
                assert_eq!(sequence(&v, true, batch), sequence(&v, false, batch));
            }
        }
    }

    #[test]
    fn direct_emission_preserves_order_and_source_gaps() {
        let mut v = Vec::new();
        for i in 0..512u64 {
            v.push((
                (i / 128) as usize,
                (i / 32) as usize,
                i * 4,
                i * 4 + i / 7,
                4,
                (i / 9) as usize % 2,
            ));
        }
        assert!(linear(v.len(), &|i| v[i]));
        for batch in [false, true] {
            assert_eq!(sequence(&v, true, batch), sequence(&v, false, batch));
        }
        // A source change does not allow overlap in the same destination.
        v[32].2 = v[31].2;
        assert!(!linear(v.len(), &|i| v[i]));
    }

    // The pre-streaming implementation: independent of the new emitter,
    // and with the original reference planner rather than its fast paths.
    fn original_emission(v: &[Info], batch: bool) -> Vec<Vec<(usize, u64)>> {
        let spans: Vec<_> = v.iter().map(|c| (c.0, c.2, c.4)).collect();
        let mut runs = super::super::copy_runs_tests::copy_runs_ref(&spans);
        runs.iter_mut()
            .map(|run| {
                if !batch {
                    return run.iter().map(|&i| (i, v[i].4)).collect();
                }
                if run.len() > 2 {
                    run.sort_unstable_by_key(|&i| (v[i].0, v[i].1, v[i].2));
                }
                let mut out = Vec::new();
                let mut i = 0;
                while i < run.len() {
                    let first = run[i];
                    let (dst, src, at, off, mut len, class) = v[first];
                    while i + 1 < run.len() {
                        let next = v[run[i + 1]];
                        if (dst, src, class) == (next.0, next.1, next.5)
                            && at + len == next.2
                            && off + len == next.3
                        {
                            len += next.4;
                            i += 1;
                        } else {
                            break;
                        }
                    }
                    out.push((first, len));
                    i += 1;
                }
                out
            })
            .collect()
    }

    // A separate byte-level oracle, not the same interval algorithm.
    // Bytes encode their exact source resource and offset. Every emitted
    // run must write each destination byte at most once, and the final
    // result (including unwritten gaps) must equal serial input writes.
    fn check_copy_bytes(v: &[Info]) {
        const SIZE: usize = 512;
        let mut expected = vec![[None; SIZE]; 10];
        for &(dst, src, at, off, len, _) in v {
            for i in 0..len {
                expected[dst][(at + i) as usize] = Some((src, off + i));
            }
        }
        for batch in [false, true] {
            let runs = sequence(v, true, batch);
            assert_eq!(
                runs,
                original_emission(v, batch),
                "emission/class/order changed: {v:?}"
            );
            let mut actual = vec![[None; SIZE]; 10];
            for run in runs {
                let mut written = vec![[false; SIZE]; 10];
                for (index, len) in run {
                    let (dst, src, at, off, _, _) = v[index];
                    for i in 0..len {
                        let byte = (at + i) as usize;
                        assert!(!written[dst][byte], "overlap in a barrier interval");
                        written[dst][byte] = true;
                        actual[dst][byte] = Some((src, off + i));
                    }
                }
            }
            assert_eq!(actual, expected, "last-writer bytes changed: {v:?}");
        }
    }

    #[test]
    fn copy_emission_preserves_serial_bytes_and_original_runs() {
        // Explicitly exercise the 15/16-item shortcut threshold and
        // the eight-destination bounded scan, with distinct classes,
        // source identities, source gaps and adjacent/overlapping writes.
        for n in [1, 2, 15, 16, 17, 64, 128] {
            for destinations in [1, 8, 9, 10] {
                let v: Vec<Info> = (0..n)
                    .map(|i| {
                        (
                            i % destinations,
                            i / 16 % 3,
                            (i / destinations * 3) as u64,
                            (i * 3) as u64,
                            3,
                            i / 4 % 4,
                        )
                    })
                    .collect();
                check_copy_bytes(&v);
                let mut ordered = v.clone();
                ordered.sort_unstable_by_key(|c| (c.0, c.1, c.2));
                check_copy_bytes(&ordered);
                let mut overlapping = v;
                overlapping.extend([(0, 2, 0, 7, 6, 3), (0, 1, 4, 19, 7, 0)]);
                check_copy_bytes(&overlapping);
            }
        }

        let mut seed = 0x4d69_7a42_88bc_1234u64;
        let mut next = || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed
        };
        for trial in 0..2200 {
            let n = trial % 97;
            let mut v = Vec::with_capacity(n);
            for i in 0..n {
                let dst = (next() % 10) as usize;
                let src = (next() % 3) as usize;
                let at = if trial % 4 == 0 {
                    (i * 4) as u64
                } else {
                    next() % 128
                };
                let off = next() % 480;
                let len = 1 + next() % 16;
                v.push((dst, src, at, off, len, (next() % 4) as usize));
            }
            if trial % 4 == 0 {
                v.sort_unstable_by_key(|c| (c.0, c.1, c.2));
            }
            check_copy_bytes(&v);
        }
    }

    #[test]
    fn direct_proof_rejects_unrepresentable_destination_end() {
        for v in [
            [(0, 0, u64::MAX - 1, 0, 2, 0)],
            [(0, 0, u64::MAX, 0, 1, 0)],
            [(0, 0, 0, 0, 0, 0)],
        ] {
            assert!(!linear(v.len(), &|i| v[i]));
            let plan = prepare(v.len(), |i| v[i], || vec![vec![0]]);
            assert!(matches!(plan, Runs::Indexed(_)));
        }
    }

    #[test]
    #[ignore = "requires a hardware D3D12 adapter; run in an isolated process"]
    fn production_copy_queue_preserves_bytes_on_hardware() {
        use super::super::*;
        use windows::Win32::Foundation::{CloseHandle, WAIT_OBJECT_0};

        const SIZE: usize = 512;
        const TEST_SUBMISSION: u64 = u64::MAX;
        let host = host().expect("LARP D3D12 host");
        let adapter = host.adapter.as_ref().expect("hardware adapter");
        let desc = unsafe { adapter.GetDesc1() }.unwrap();
        assert_eq!(desc.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32, 0);
        eprintln!(
            "adapter: {}; copy batching: {}",
            String::from_utf16_lossy(&desc.Description).trim_end_matches('\0'),
            crate::perf_flags::opt_copy_batch()
        );
        if d3d12_debug_on() {
            assert!(
                host.messages.is_some(),
                "requested D3D12 debug layer must be available"
            );
        }
        eprintln!("D3D12 debug messages: {}", host.messages.is_some());
        let _submission = host.submitted.lock().unwrap();
        let classes = [
            CopyClass::Heap,
            CopyClass::Object,
            CopyClass::Taken,
            CopyClass::Pieces,
        ];
        let data: Vec<Vec<u8>> = (0..3)
            .map(|src| {
                (0..SIZE)
                    .map(|i| ((src * 97 + i * 17 + (i >> 3)) % 251) as u8)
                    .collect()
            })
            .collect();
        let sources: Vec<_> = data
            .iter()
            .map(|bytes| {
                let (buffer, mapped) = host
                    .upload_buffer(Pool::Upload, SIZE as u64)
                    .expect("upload");
                unsafe {
                    std::ptr::copy_nonoverlapping(bytes.as_ptr(), mapped, SIZE);
                    buffer.Unmap(0, None);
                }
                buffer
            })
            .collect();
        let make_card_buffer = || {
            let heap = D3D12_HEAP_PROPERTIES {
                Type: D3D12_HEAP_TYPE_DEFAULT,
                CreationNodeMask: 1,
                VisibleNodeMask: 1,
                ..Default::default()
            };
            let desc = D3D12_RESOURCE_DESC {
                Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
                Width: SIZE as u64,
                Height: 1,
                DepthOrArraySize: 1,
                MipLevels: 1,
                SampleDesc: DXGI_SAMPLE_DESC {
                    Count: 1,
                    Quality: 0,
                },
                Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
                ..Default::default()
            };
            let mut resource: Option<ID3D12Resource> = None;
            unsafe {
                host.device.CreateCommittedResource(
                    &heap,
                    D3D12_HEAP_FLAG_NONE,
                    &desc,
                    D3D12_RESOURCE_STATE_COMMON,
                    None,
                    &mut resource,
                )
            }
            .unwrap();
            resource.unwrap()
        };
        let direct: Vec<Info> = (0..32)
            .map(|i| (0, 1, (i * 8) as u64, (i * 8) as u64, 8, i / 8 % 4))
            .collect();
        let mut mixed: Vec<Info> = (0..48)
            .map(|i| {
                (
                    i % 2,
                    i / 3 % 3,
                    (i / 2 * 8) as u64,
                    (i * 5) as u64,
                    8,
                    i % 4,
                )
            })
            .collect();
        mixed.extend([
            (0, 1, 12, 21, 19, 1),
            (0, 2, 16, 101, 12, 2),
            (1, 0, 24, 88, 16, 3),
            (0, 0, 12, 199, 4, 0),
        ]);
        // An empty submission must not signal or consume a new fence value.
        let initial = host.copy_sent.load(Ordering::Acquire);
        let initial_signals = COPY_COUNTS[COPY_SIGNAL_COUNT].load(Ordering::Relaxed);
        host.copy_send_refs(TEST_SUBMISSION, &[]);
        host.signal_copies();
        assert_eq!(host.copy_sent.load(Ordering::Acquire), initial);
        assert_eq!(
            COPY_COUNTS[COPY_SIGNAL_COUNT].load(Ordering::Relaxed),
            initial_signals
        );

        for (case, copies) in [direct, mixed].into_iter().enumerate() {
            let dst = [make_card_buffer(), make_card_buffer()];
            let readback = [
                host.read_back_buffer(Pool::ReadBack, SIZE as u64)
                    .expect("readback"),
                host.read_back_buffer(Pool::ReadBack, SIZE as u64)
                    .expect("readback"),
            ];
            let init: Vec<_> = dst
                .iter()
                .map(|to| CopyRef {
                    class: CopyClass::Heap,
                    to,
                    from: &sources[0],
                    at: 0,
                    offset: 0,
                    len: SIZE as u64,
                })
                .collect();
            let before = host.copy_sent.load(Ordering::Acquire);
            let signals = COPY_COUNTS[COPY_SIGNAL_COUNT].load(Ordering::Relaxed);
            host.copy_send_refs(TEST_SUBMISSION, &init);
            assert!(COPIES_UNSIGNALLED.load(Ordering::Relaxed));
            assert_eq!(host.copy_sent.load(Ordering::Acquire), before);
            host.signal_copies();
            let first = before + 1;
            assert_eq!(host.copy_sent.load(Ordering::Acquire), first);
            assert!(!COPIES_UNSIGNALLED.load(Ordering::Relaxed));
            host.signal_copies(); // Empty prep must not enqueue another signal.
            assert_eq!(host.copy_sent.load(Ordering::Acquire), first);
            assert_eq!(
                COPY_COUNTS[COPY_SIGNAL_COUNT].load(Ordering::Relaxed),
                signals + 1
            );
            // The early signal must reach the GPU without any call to
            // behind_copies or a graphics submission.
            unsafe {
                let event = CreateEventW(None, false, false, None).unwrap();
                host.copy_fence.SetEventOnCompletion(first, event).unwrap();
                let waited = WaitForSingleObject(event, 10_000);
                CloseHandle(event).unwrap();
                assert_eq!(waited, WAIT_OBJECT_0, "early copy-fence completion");
                assert_eq!(host.copy_fence.GetCompletedValue(), first);
            }
            let mut expected = [data[0].clone(), data[0].clone()];
            let refs: Vec<_> = copies
                .iter()
                .map(|&(d, s, at, off, len, class)| {
                    expected[d][at as usize..(at + len) as usize]
                        .copy_from_slice(&data[s][off as usize..(off + len) as usize]);
                    CopyRef {
                        class: classes[class],
                        to: &dst[d],
                        from: &sources[s],
                        at,
                        offset: off,
                        len,
                    }
                })
                .collect();
            let info = |i: usize| {
                let c = &refs[i];
                (
                    c.to.as_raw() as usize,
                    c.from.as_raw() as usize,
                    c.at,
                    c.offset,
                    c.len,
                    c.class as usize,
                )
            };
            assert_eq!(linear(refs.len(), &info), case == 0, "exercise both paths");
            // Hold the copy queue at a fence so that the graphics queue
            // really has to wait for the new uploads, not the earlier value.
            // A watchdog releases the gate if a regression blocks the CPU.
            let gate: ID3D12Fence =
                unsafe { host.device.CreateFence(0, D3D12_FENCE_FLAG_NONE) }.unwrap();
            unsafe { host.copy_queue.Wait(&gate, 1) }.unwrap();
            let (cancel, stopped) = std::sync::mpsc::channel::<()>();
            let watchdog_gate = gate.clone();
            let watchdog = std::thread::spawn(move || {
                if stopped
                    .recv_timeout(std::time::Duration::from_secs(10))
                    .is_err()
                {
                    let _ = unsafe { watchdog_gate.Signal(1) };
                }
            });
            host.copy_send_refs(TEST_SUBMISSION, &refs);
            assert!(COPIES_UNSIGNALLED.load(Ordering::Relaxed));
            let second = first + 1;
            if case == 0 {
                host.signal_copies();
                assert_eq!(host.copy_sent.load(Ordering::Acquire), second);
                assert!(!COPIES_UNSIGNALLED.load(Ordering::Relaxed));
            } else {
                // The legacy wait site must still signal uploads that arrive
                // after the earlier signal, rather than waiting on stale work.
                assert_eq!(host.copy_sent.load(Ordering::Acquire), first);
            }
            let graphics = crate::queues::GRAPHICS;
            host.behind_copies(graphics);
            assert_eq!(host.copy_sent.load(Ordering::Acquire), second);
            assert_eq!(host.copy_waited.lock().unwrap()[graphics], second);
            assert!(!COPIES_UNSIGNALLED.load(Ordering::Relaxed));
            host.behind_copies(graphics);
            assert_eq!(host.copy_sent.load(Ordering::Acquire), second);
            assert_eq!(
                COPY_COUNTS[COPY_SIGNAL_COUNT].load(Ordering::Relaxed),
                signals + 2
            );
            let list = host.new_list().unwrap();
            for i in 0..2 {
                unsafe {
                    list.list
                        .CopyBufferRegion(&readback[i], 0, &dst[i], 0, SIZE as u64)
                };
            }
            list.close();
            // Readback on the graphics queue, behind the real copy-queue
            // fence; buffers and lists remain alive until GPU completion.
            unsafe {
                let fence: ID3D12Fence = host.device.CreateFence(0, D3D12_FENCE_FLAG_NONE).unwrap();
                let event = CreateEventW(None, false, false, None).unwrap();
                host.queues[graphics].ExecuteCommandLists(&[Some(list.list.cast().unwrap())]);
                host.queues[graphics].Signal(&fence, 1).unwrap();
                fence.SetEventOnCompletion(1, event).unwrap();
                let before_release = WaitForSingleObject(event, 50);
                assert_eq!(
                    gate.GetCompletedValue(),
                    0,
                    "watchdog released gate prematurely"
                );
                gate.Signal(1).unwrap();
                let _ = cancel.send(());
                watchdog.join().unwrap();
                assert_eq!(
                    before_release,
                    windows::Win32::Foundation::WAIT_TIMEOUT,
                    "graphics completed before the copy-queue gate was released"
                );
                let waited = WaitForSingleObject(event, 10_000);
                CloseHandle(event).unwrap();
                assert_eq!(waited, WAIT_OBJECT_0, "graphics readback fence");
                assert_eq!(fence.GetCompletedValue(), 1);
                assert_eq!(host.copy_fence.GetCompletedValue(), second);
                host.device.GetDeviceRemovedReason().unwrap();
                for i in 0..2 {
                    let mut ptr = std::ptr::null_mut();
                    let range = D3D12_RANGE {
                        Begin: 0,
                        End: SIZE,
                    };
                    readback[i].Map(0, Some(&range), Some(&mut ptr)).unwrap();
                    let got = std::slice::from_raw_parts(ptr.cast::<u8>(), SIZE).to_vec();
                    readback[i].Unmap(0, Some(&D3D12_RANGE { Begin: 0, End: 0 }));
                    assert_eq!(got, expected[i], "case {case}, destination {i}");
                }
            }
        }
        assert_eq!(
            host.log_messages(),
            None,
            "D3D12 validation reported an error"
        );
        // This ignored test owns all synthetic submissions and runs in
        // its own process. The graphics fence above retired all of them.
        let retired = {
            let mut lists = COPY_LISTS.lock().unwrap();
            let mut retired = Vec::new();
            let mut i = 0;
            while i < lists.len() {
                if lists[i].0 == TEST_SUBMISSION {
                    retired.push(lists.swap_remove(i));
                } else {
                    i += 1;
                }
            }
            retired
        };
        drop(retired);
    }
}
