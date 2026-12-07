//! Raise only a pipeline worker that a title thread actually waits for.
//! Keep the boost scoped to the current job; all priority changes and
//! handle retirement for a worker are serialized by that worker's lock.

use super::Pending;
use std::sync::Mutex;
use std::sync::atomic::{
    AtomicU64,
    Ordering::{Relaxed, SeqCst},
};
use windows_sys::Win32::Foundation::{CloseHandle, DuplicateHandle, HANDLE};
use windows_sys::Win32::System::Threading::{
    GetCurrentProcess, GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_BELOW_NORMAL,
    THREAD_PRIORITY_NORMAL, THREAD_QUERY_LIMITED_INFORMATION, THREAD_SET_LIMITED_INFORMATION,
};

const SLOTS: usize = 32; // worker_count clamps at 32.
static WORKERS: [Mutex<State>; SLOTS] = [const { Mutex::new(State::new()) }; SLOTS];
static BOOSTS: AtomicU64 = AtomicU64::new(0);
static FAILURES: AtomicU64 = AtomicU64::new(0);

pub(super) fn counts() -> (u64, u64) {
    (BOOSTS.load(Relaxed), FAILURES.load(Relaxed))
}

#[derive(Default)]
struct State {
    // A real handle, owned by Registration, used only under this lock.
    handle: usize,
    normal: Option<bool>,
    boosted: bool,
}

impl State {
    const fn new() -> Self {
        Self {
            handle: 0,
            normal: None,
            boosted: false,
        }
    }

    fn set(&mut self, normal: bool, set: impl FnOnce(bool) -> bool) -> bool {
        if self.normal == Some(normal) {
            return true;
        }
        if set(normal) {
            self.normal = Some(normal);
            true
        } else {
            self.normal = None;
            FAILURES.fetch_add(1, Relaxed);
            false
        }
    }

    fn boost(&mut self, set: impl FnOnce(bool) -> bool) -> bool {
        if self.boosted || !self.set(true, set) {
            return false;
        }
        self.boosted = true;
        BOOSTS.fetch_add(1, Relaxed);
        true
    }

    fn begin(&mut self, base: bool, urgent: bool, set: impl FnOnce(bool) -> bool) {
        // A waiter can boost between queue pop and begin. Do not undo it.
        if urgent {
            self.boost(set);
        } else if !self.boosted {
            self.set(base, set);
        }
    }

    fn finish(&mut self, base: bool, set: impl FnOnce(bool) -> bool) {
        if self.boosted {
            self.boosted = false;
            self.set(base, set);
        }
    }
}

pub(super) fn own_priority(normal: bool) -> bool {
    // SAFETY: a valid pseudo-handle for the calling thread.
    unsafe { SetThreadPriority(GetCurrentThread(), value(normal)) != 0 }
}

fn value(normal: bool) -> i32 {
    if normal {
        THREAD_PRIORITY_NORMAL
    } else {
        THREAD_PRIORITY_BELOW_NORMAL
    }
}

/// One worker's registration. The handle never escapes its slot lock.
pub(super) struct Registration {
    id: u32,
}

impl Registration {
    pub(super) fn new(index: usize) -> Self {
        assert!(index < SLOTS);
        let mut handle: HANDLE = std::ptr::null_mut();
        // SAFETY: duplicate this thread's pseudo-handle for our process.
        let ok = unsafe {
            DuplicateHandle(
                GetCurrentProcess(),
                GetCurrentThread(),
                GetCurrentProcess(),
                &mut handle,
                THREAD_QUERY_LIMITED_INFORMATION | THREAD_SET_LIMITED_INFORMATION,
                0,
                0,
            ) != 0
        };
        let mut state = WORKERS[index].lock().unwrap_or_else(|e| e.into_inner());
        assert_eq!(state.handle, 0, "each pipeline worker owns its slot");
        *state = State {
            handle: if ok { handle as usize } else { 0 },
            ..State::new()
        };
        if !ok {
            FAILURES.fetch_add(1, Relaxed);
            tracing::warn!(
                worker = index,
                "pipeline priority: cannot duplicate worker handle"
            );
        }
        Self {
            id: (index + 1) as u32,
        }
    }

    pub(super) fn id(&self) -> u32 {
        self.id
    }

    fn state(&self) -> std::sync::MutexGuard<'_, State> {
        WORKERS[(self.id - 1) as usize]
            .lock()
            .unwrap_or_else(|e| e.into_inner())
    }

    pub(super) fn begin<'a>(&'a self, p: &'a Pending, base: bool) -> Job<'a> {
        let job = Job {
            worker: self,
            pipeline: &p.maker,
            base,
        };
        self.state()
            .begin(base, p.priority_waiter.load(SeqCst), own_priority);
        job
    }
}

impl Drop for Registration {
    fn drop(&mut self) {
        let mut state = self.state();
        let handle = std::mem::take(&mut state.handle);
        *state = State::new();
        // No waiter can retain a handle outside this lock or use a retired
        // handle whose numeric value Windows subsequently reassigns.
        if handle != 0 {
            // SAFETY: this registration owns the sole duplicated handle.
            unsafe {
                CloseHandle(handle as HANDLE);
            }
        }
    }
}

/// Clear ownership and lower priority under the same lock as external raises.
/// A warm-only job can release its queue entry before returning; its old
/// guard may not clear the maker of a newer job.
pub(super) struct Job<'a> {
    worker: &'a Registration,
    pipeline: &'a std::sync::atomic::AtomicU32,
    base: bool,
}
pub(super) fn clear_maker(maker: &std::sync::atomic::AtomicU32, id: u32) {
    let _ = maker.compare_exchange(id, 0, SeqCst, SeqCst);
}
impl Drop for Job<'_> {
    fn drop(&mut self) {
        let mut state = self.worker.state();
        clear_maker(self.pipeline, self.worker.id);
        state.finish(self.base, own_priority);
    }
}

/// Mark an actual blocking wait, not every first draw (some use an existing
/// fallback). Store-before-load and the worker's maker-store-before-waiter-
/// load are sequentially consistent: either the waiter sees the worker or
/// the worker sees the demand. Ready and stale jobs are checked under lock.
pub(super) fn demand(p: &Pending) {
    if !crate::perf_flags::opt_pipeline_boost() || p.made.get().is_some() {
        return;
    }
    p.priority_waiter.store(true, SeqCst);
    raise_maker(p);
}

fn raise_maker(p: &Pending) -> bool {
    let id = p.maker.load(SeqCst);
    let Some(slot) = id.checked_sub(1).and_then(|i| WORKERS.get(i as usize)) else {
        return false;
    };
    let mut state = slot.lock().unwrap_or_else(|e| e.into_inner());
    if p.maker.load(SeqCst) != id || p.made.get().is_some() {
        return false;
    }
    let handle = state.handle;
    if handle == 0 {
        return false;
    }
    // SAFETY: the slot owns the live duplicated handle under this lock.
    state.boost(|normal| unsafe { SetThreadPriority(handle as HANDLE, value(normal)) != 0 })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, AtomicU32};
    use std::sync::{Arc, Barrier, mpsc};
    use std::time::Duration;

    #[test]
    fn priority_is_scoped_and_begin_cannot_undo_a_raise() {
        let mut state = State::new();
        let mut os = Vec::new();
        state.begin(false, false, |v| {
            os.push(v);
            true
        });
        assert!(state.boost(|v| {
            os.push(v);
            true
        }));
        assert!(!state.boost(|_| panic!("duplicate raise")));
        state.begin(false, false, |_| panic!("lowered over a raise"));
        state.finish(false, |v| {
            os.push(v);
            true
        });
        state.begin(false, false, |_| panic!("redundant set"));
        assert_eq!(os, [false, true, false]);
        assert_eq!(state.normal, Some(false));
        assert!(!state.boosted);
    }

    #[test]
    fn failed_priority_change_can_recover_without_assuming_success() {
        let mut state = State::new();
        assert!(!state.boost(|_| false));
        assert_eq!(state.normal, None);
        assert!(!state.boosted);
        assert!(state.boost(|v| v));
        state.finish(false, |_| false);
        assert_eq!(state.normal, None);
        assert!(!state.boosted);
        state.begin(false, false, |v| !v);
        assert_eq!(state.normal, Some(false));
    }

    #[test]
    fn waiter_and_job_publication_cannot_both_miss() {
        // Independent exhaustive SC ordering model for the two stores and
        // two loads, respecting program order on each side.
        for events in [
            [0, 1, 2, 3],
            [0, 2, 1, 3],
            [0, 2, 3, 1],
            [2, 0, 1, 3],
            [2, 0, 3, 1],
            [2, 3, 0, 1],
        ] {
            let (mut waiter, mut maker, mut saw_worker, mut saw_waiter) =
                (false, false, false, false);
            for e in events {
                match e {
                    0 => waiter = true,
                    1 => saw_worker = maker,
                    2 => maker = true,
                    3 => saw_waiter = waiter,
                    _ => unreachable!(),
                }
            }
            assert!(saw_worker || saw_waiter, "{events:?}");
        }
        let maker = AtomicU32::new(0);
        let demand = AtomicBool::new(false);
        let barrier = Barrier::new(2);
        let saw_waiter = AtomicBool::new(false);
        std::thread::scope(|s| {
            let worker = s.spawn(|| {
                for _ in 0..10000 {
                    barrier.wait();
                    maker.store(1, SeqCst);
                    saw_waiter.store(demand.load(SeqCst), SeqCst);
                    barrier.wait();
                    barrier.wait();
                }
            });
            for _ in 0..10000 {
                maker.store(0, SeqCst);
                demand.store(false, SeqCst);
                barrier.wait();
                demand.store(true, SeqCst);
                let saw_worker = maker.load(SeqCst) != 0;
                barrier.wait();
                assert!(saw_worker || saw_waiter.load(SeqCst));
                barrier.wait();
            }
            worker.join().unwrap();
        });
    }

    #[test]
    #[ignore = "isolated Windows worker scheduling integration test"]
    fn real_windows_worker_boost_and_restore() {
        use super::super::{QUEUED, Queue};
        use windows_sys::Win32::System::Threading::{
            GetThreadPriority, THREAD_PRIORITY_BELOW_NORMAL, THREAD_PRIORITY_NORMAL,
        };
        assert!(crate::perf_flags::opt_pipeline_boost());
        let worker_index = SLOTS - 1;
        let id = (worker_index + 1) as u32;
        let a = Arc::new(Pending::new(Vec::new(), None));
        let b = Arc::new(Pending::new(Vec::new(), None));
        let (ready_tx, ready_rx) = mpsc::channel();
        let (step_tx, step_rx) = mpsc::channel();
        let (done_tx, done_rx) = mpsc::channel();
        let a_worker = a.clone();
        let b_worker = b.clone();
        let worker = std::thread::spawn(move || {
            let reg = Registration::new(worker_index);
            assert_eq!(reg.id(), id);
            let get = || unsafe { GetThreadPriority(GetCurrentThread()) };
            // Claim and start background work at below-normal priority.
            let mut queue = Queue::new();
            assert_eq!(queue.push(&a_worker, QUEUED), Some(true));
            assert!(Arc::ptr_eq(&queue.pop(id).unwrap(), &a_worker));
            assert_eq!(a_worker.maker.load(SeqCst), id);
            let job = reg.begin(&a_worker, false);
            assert_eq!(get(), THREAD_PRIORITY_BELOW_NORMAL);
            ready_tx.send(1).unwrap();
            step_rx.recv_timeout(Duration::from_secs(5)).unwrap();
            assert_eq!(get(), THREAD_PRIORITY_NORMAL);
            drop(job);
            assert_eq!(get(), THREAD_PRIORITY_BELOW_NORMAL);
            assert_eq!(a_worker.maker.load(SeqCst), 0);
            // A real wait marked before the worker claimed the next job.
            assert_eq!(queue.push(&b_worker, QUEUED), Some(true));
            assert!(Arc::ptr_eq(&queue.pop(id).unwrap(), &b_worker));
            let job = reg.begin(&b_worker, false);
            assert_eq!(get(), THREAD_PRIORITY_NORMAL);
            ready_tx.send(2).unwrap();
            step_rx.recv_timeout(Duration::from_secs(5)).unwrap();
            // Simulate warm-only release to a different worker before
            // old job guard exits. It must not erase new ownership.
            b_worker.maker.store(id - 1, SeqCst);
            drop(job);
            assert_eq!(b_worker.maker.load(SeqCst), id - 1);
            assert_eq!(get(), THREAD_PRIORITY_BELOW_NORMAL);
            drop(reg);
            done_tx.send(()).unwrap();
        });
        // Demand on queued work gets picked up by begin.
        demand(&b);
        assert!(b.priority_waiter.load(SeqCst));
        assert_eq!(ready_rx.recv_timeout(Duration::from_secs(5)).unwrap(), 1);
        demand(&a);
        assert!(a.priority_waiter.load(SeqCst));
        assert!(
            WORKERS[worker_index].lock().unwrap().boosted,
            "external Windows SetThreadPriority"
        );
        assert!(!raise_maker(&a), "boost once per job");
        step_tx.send(()).unwrap();
        assert_eq!(ready_rx.recv_timeout(Duration::from_secs(5)).unwrap(), 2);
        assert!(!raise_maker(&a), "finished job cannot boost new job");
        step_tx.send(()).unwrap();
        done_rx.recv_timeout(Duration::from_secs(5)).unwrap();
        worker.join().unwrap();
        assert_eq!(WORKERS[worker_index].lock().unwrap().handle, 0);
        assert!(!raise_maker(&a), "retired handle never used");
        eprintln!(
            "Windows worker: below normal -> normal -> below normal; stale owner rejected, handle closed"
        );
    }
}
