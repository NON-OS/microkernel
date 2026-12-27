// NONOS Operating System (AGPL-3.0-or-later)
//! The run queue and what a core does with a process: it runs until the test
//! lets go of it, then its core is idle once more.

use std::collections::{BTreeMap, VecDeque};
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::Mutex;

use crate::machine::{alive, cpu_id, masked, CORES};
use crate::smp::state::CPU_DESCRIPTORS;

static QUEUE: Mutex<VecDeque<u32>> = Mutex::new(VecDeque::new());
/// Which core ran each process.
static RAN: Mutex<BTreeMap<u32, usize>> = Mutex::new(BTreeMap::new());
static HOLD: AtomicBool = AtomicBool::new(false);
static RESCHEDULE: [AtomicBool; CORES] = [const { AtomicBool::new(false) }; CORES];
type AfterEmpty = (usize, fn());

/// What another core does right after the core named has found the queue empty,
/// run once.
static AFTER_EMPTY: Mutex<Option<AfterEmpty>> = Mutex::new(None);

pub fn forget() {
    QUEUE.lock().unwrap().clear();
    RAN.lock().unwrap().clear();
    HOLD.store(false, SeqCst);
    *AFTER_EMPTY.lock().unwrap() = None;
    RESCHEDULE.iter().for_each(|flag| flag.store(false, SeqCst));
}

/// Make `pid` runnable, as a spawn or a wake does.
pub fn queue(pid: u32) {
    QUEUE.lock().unwrap().push_back(pid);
    crate::smp::wake_idle_cpu();
}

pub fn ran() -> BTreeMap<u32, usize> {
    RAN.lock().unwrap().clone()
}

/// Processes keep their core while this is on.
pub fn hold(on: bool) {
    HOLD.store(on, SeqCst);
}

pub fn after_empty(cpu: usize, act: fn()) {
    *AFTER_EMPTY.lock().unwrap() = Some((cpu, act));
}

pub mod accounting {
    pub fn idle_enter() {}
    pub fn idle_leave() {}
}

pub mod scheduler {
    use super::*;

    pub mod dispatch {
        use super::*;

        pub fn runnable_process_count() -> usize {
            alive();
            let count = QUEUE.lock().unwrap().len();
            let mut after = AFTER_EMPTY.lock().unwrap();
            if count == 0 && after.is_some_and(|(cpu, _)| cpu == cpu_id()) {
                let act = after.take().unwrap().1;
                drop(after);
                std::thread::spawn(act).join().unwrap();
            }
            count
        }
    }

    pub mod preemption {
        use super::*;

        pub fn need_reschedule() -> bool {
            RESCHEDULE[cpu_id()].load(SeqCst)
        }
        pub fn set_reschedule() {
            RESCHEDULE[cpu_id()].store(true, SeqCst);
        }
        pub fn clear_reschedule() {
            RESCHEDULE[cpu_id()].store(false, SeqCst);
        }
    }

    pub mod selection {
        use super::*;

        pub fn select_next_process() -> Option<u32> {
            QUEUE.lock().unwrap().pop_front()
        }

        pub fn switch_to_process(pid: u32) {
            assert!(masked(), "a tick could come inside the switch");
            assert!(!CPU_DESCRIPTORS[cpu_id()].idle.load(SeqCst), "a wake would be spent here");
            let before = RAN.lock().unwrap().insert(pid, cpu_id());
            assert_eq!(before, None, "process {pid} ran twice");
            while HOLD.load(SeqCst) {
                alive();
                std::thread::yield_now();
            }
        }
    }
}
