// NONOS Operating System (AGPL-3.0-or-later)
//! Which cores take processes: those that hold what the boot CPU holds, and
//! none before it has said what that is.

use std::collections::BTreeSet;
use std::sync::atomic::Ordering::SeqCst;
use std::time::{Duration, Instant};

use crate::arch::aarch64::user_cpu::{publish, record::Record};
use crate::arch::interrupt_controller::Ipi;
use crate::machine::{send_ipi, start, CORES};
use crate::process::{hold, queue, ran};
use crate::smp::state::CPU_DESCRIPTORS;
use crate::sys::serial::SAID;

pub fn alike() -> [Record; CORES] {
    [Record { sctlr: 0x30d0_198d, tcr: 0x25_b510, cntkctl: 3, ..Record::default() }; CORES]
}

pub fn until(what: &str, done: impl Fn() -> bool) {
    let start = Instant::now();
    while !done() {
        assert!(start.elapsed() < Duration::from_secs(20), "never came: {what}");
        std::thread::sleep(Duration::from_millis(1));
    }
}

fn idle(cpu: usize) -> bool {
    CPU_DESCRIPTORS[cpu].idle.load(SeqCst)
}

pub fn all_idle(but: &[usize]) {
    until("every core idle", || (1..CORES).all(|cpu| idle(cpu) || but.contains(&cpu)));
}

/// Queue `pids`, each once the one before it has a core: a core that is woken
/// and looks once more may take the wake of the next as well, whose process
/// then waits for a tick, and there is none here.
fn queue_each(pids: std::ops::RangeInclusive<u32>) {
    for pid in pids {
        queue(pid);
        until("a core for it", || ran().contains_key(&pid));
    }
}

fn cores() -> BTreeSet<usize> {
    ran().into_values().collect()
}

#[test]
fn every_secondary_runs_a_process_at_the_same_time() {
    let _turn = start(alike());
    publish();
    all_idle(&[]);
    hold(true);
    queue_each(1..=9);
    assert_eq!(cores(), (1..CORES).collect());
    assert!((1..CORES).all(|cpu| !idle(cpu)));
    // A tenth waits for whichever core is free first.
    queue(CORES as u32);
    hold(false);
    until("the last one", || ran().len() == CORES);
    all_idle(&[]);
    assert_eq!(*SAID.lock().unwrap(), Vec::<String>::new());
}

#[test]
fn a_performance_core_is_woken_first() {
    let _turn = start(alike());
    publish();
    all_idle(&[]);
    hold(true);
    queue_each(1..=4);
    assert_eq!(cores(), [6, 7, 8, 9].into());
    hold(false);
}

#[test]
fn a_core_that_differs_takes_nothing_and_says_what_differs() {
    let mut held = alike();
    held[3].sctlr |= 1 << 19;
    held[8].open = 1;
    let _turn = start(held);
    publish();
    all_idle(&[3, 8]);
    hold(true);
    queue_each(1..=7);
    // One more has to wait, whatever interrupts the two that may not.
    queue(8);
    [3, 8].into_iter().for_each(|cpu| send_ipi(cpu, Ipi::Reschedule).unwrap());
    std::thread::sleep(Duration::from_millis(100));
    assert_eq!((cores(), ran().len()), ([1, 2, 4, 5, 6, 7, 9].into(), 7));
    assert!(!idle(3) && !idle(8), "a wake would be spent on it");
    hold(false);
    until("the last one", || ran().len() == 8);
    let mut said = SAID.lock().unwrap().clone();
    said.sort();
    let line = |cpu, what| {
        format!("[SMP] cpu={cpu} runs no user code: {what} differs from the boot CPU in ")
    };
    assert_eq!(said, [line(3, "SCTLR_EL1") + "0x80000", line(8, "speculation") + "0x1"]);
}

#[test]
fn nothing_is_taken_before_the_boot_cpu_has_said_what_it_holds() {
    let _turn = start(alike());
    queue(1);
    std::thread::sleep(Duration::from_millis(50));
    assert!(ran().is_empty() && (1..CORES).all(|cpu| !idle(cpu)));
    publish();
    until("the process that waited", || ran().len() == 1);
}
