// NONOS Operating System (AGPL-3.0-or-later)
//! Which idle CPU is offered work: a performance core first for work someone
//! waits on, an efficiency core first for background work, and the other kind
//! once the first has none idle.

use std::sync::atomic::Ordering::SeqCst;

use crate::loop_tests::alike;
use crate::machine::{pending, start, CORES};
use crate::smp::state::CPU_DESCRIPTORS;
use crate::smp::{wake_idle_cpu, wake_idle_cpu_for_background};

/// Every other CPU halted: whom each of ten wakes in a row goes to, asked by
/// CPU 0, an efficiency core itself.
fn order(wake: fn()) -> Vec<usize> {
    let _turn = start(alike());
    for cpu in &CPU_DESCRIPTORS[..CORES] {
        cpu.idle.store(true, SeqCst);
    }
    let mut told = Vec::new();
    for _ in 0..CORES {
        wake();
        let fresh: Vec<_> = (0..CORES).filter(|c| pending(*c) && !told.contains(c)).collect();
        assert!(fresh.len() <= 1, "one wake told {fresh:?}");
        told.extend(fresh);
    }
    assert!(CPU_DESCRIPTORS[0].idle.load(SeqCst), "the caller told itself");
    told
}

#[test]
fn work_someone_waits_on_takes_the_performance_cores_first() {
    assert_eq!(order(wake_idle_cpu), [6, 7, 8, 9, 1, 2, 3, 4, 5]);
}

#[test]
fn background_work_takes_them_last_and_still_takes_them() {
    assert_eq!(order(wake_idle_cpu_for_background), [1, 2, 3, 4, 5, 6, 7, 8, 9]);
}
