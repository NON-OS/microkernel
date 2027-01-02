// NONOS Operating System (AGPL-3.0-or-later)
//! Ten cores numbered as those of an M5, brought up by the kernel: six
//! efficiency cores in cluster 0 and four performance cores in cluster 1,
//! which set bit 16 of MPIDR_EL1 as well.

use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};

use crate::arch::aarch64::boot::multicore::{
    is_left_out, latch, online_cpu_count, roster, start_secondary_cpus,
};
use crate::arch::aarch64::cpu::{id::pack_affinity, percpu};
use crate::arch::aarch64::timer::preemption::{configure, install_on_cpu};
use crate::cores::{give, idle_cpu, info::BootInfo, machine, of, Answer, Order, TICK};
use crate::smp::topology::{core_kind, is_hybrid, record_core_kind, CoreKind};
use crate::sys::serial::SAID;

pub(crate) const M5: [u64; 10] =
    [0x0, 0x1, 0x2, 0x3, 0x4, 0x5, 0x1_0100, 0x1_0101, 0x1_0102, 0x1_0103];
static TURN: Mutex<()> = Mutex::new(());

/// The turn of one test on the console, with nothing said yet.
pub(crate) fn quiet() -> MutexGuard<'static, ()> {
    let turn = TURN.lock().unwrap_or_else(|e| e.into_inner());
    SAID.lock().unwrap().clear();
    turn
}

/// Boot on `boot`, with `odd` cores answering as said and the rest coming.
pub(crate) fn boot(boot: u64, odd: &[(u64, Answer)]) -> MutexGuard<'static, ()> {
    let turn = quiet();
    let answer = |a: u64| odd.iter().find(|o| o.0 == a).map_or(Answer::Comes, |o| o.1);
    let mut cores: Vec<_> = M5.iter().map(|&a| (a, answer(a))).collect();
    cores.sort_by_key(|core| core.0 != boot);
    machine(&cores);
    latch(&M5);
    assert!(percpu::install_here());
    configure(TICK);
    install_on_cpu().unwrap();
    start_secondary_cpus(&BootInfo);
    // As smp::init_bsp does for the boot CPU, later in the boot.
    record_core_kind(0, pack_affinity(boot));
    turn
}

/// Run the boot CPU until `done`, as its own idle loop would.
pub(crate) fn until(what: &str, done: impl Fn() -> bool) {
    let start = Instant::now();
    while !done() {
        assert!(start.elapsed() < Duration::from_secs(20), "{what}");
        idle_cpu();
    }
}

fn left_out_lines() -> Vec<String> {
    let mut said = SAID.lock().unwrap().clone();
    said.retain(|line| line.contains("left out"));
    said.sort();
    said
}

pub(crate) fn served(affinity: u64, line: u32) -> usize {
    of(affinity, |core| core.served.iter().filter(|&&l| l == line).count())
}

#[test]
fn all_ten_run_with_their_own_block_tick_and_fast_ipi() {
    for first in [0x0, 0x1_0102] {
        let _turn = boot(first, &[]);
        assert_eq!((online_cpu_count(), left_out_lines()), (10, vec![]));
        assert!(SAID.lock().unwrap().contains(&"[SMP] online=10 of 10".into()));
        for affinity in M5 {
            let index = roster::index_of(affinity).unwrap();
            until("a tick on every core", || of(affinity, |core| core.ticks > 2));
            of(affinity, |core| {
                assert_eq!(core.block, Some(index));
                let own = (affinity != first).then_some((index, pack_affinity(affinity)));
                assert_eq!(core.registered, own, "the boot CPU is registered by smp");
            });
        }
        for affinity in M5 {
            let kind = if affinity < 6 { CoreKind::Efficiency } else { CoreKind::Performance };
            let index = roster::index_of(affinity).unwrap();
            assert_eq!(core_kind(index), kind, "core {affinity:#x}");
            assert_eq!(kind.wake_pass(), usize::from(affinity < 6), "woken first");
            assert_eq!(kind.background_pass(), usize::from(affinity > 5), "left asleep");
        }
        assert!(is_hybrid());
        // Every core to every other, within its cluster and across.
        for (from, to) in M5.iter().flat_map(|&a| M5.map(|b| (a, b))).filter(|(a, b)| a != b) {
            let before = M5.map(|a| served(a, 1));
            give(from, Order::Send(pack_affinity(to), 1));
            until("the IPI arrives", || served(to, 1) > before[index(to)]);
            let after = M5.map(|a| served(a, 1));
            assert_eq!(after.iter().sum::<usize>(), before.iter().sum::<usize>() + 1);
        }
        give(M5[7], Order::Broadcast(3));
        until("the broadcast arrives", || {
            M5.iter().all(|&a| served(a, 3) == usize::from(a != M5[7]))
        });
    }
}

#[test]
fn a_core_that_stops_while_it_checks_in_holds_nobody_up() {
    let odd = [(0x2, Answer::Stops), (0x3, Answer::Returns), (0x5, Answer::Never)];
    let _turn = boot(0x0, &odd);
    assert_eq!(online_cpu_count(), 7);
    assert!(SAID.lock().unwrap().contains(&"[SMP] online=7 of 10".into()));
    let stopped = "it stopped while it checked in";
    let said = [(2, stopped), (3, stopped), (5, "it did not check in")];
    let said = said.map(|(n, why)| format!("[SMP] cpu {n} (affinity 0x{n}) is left out: {why}"));
    assert_eq!(left_out_lines(), said);
    // The one that comes back finds itself given up; no shootdown waits for either.
    until("it parks", || of(0x3, |core| core.parked));
    for (affinity, _) in odd {
        assert!(is_left_out(roster::index_of(affinity).unwrap()));
        assert_eq!(of(affinity, |core| (core.registered, core.up)), (None, false));
    }
}

#[test]
fn a_core_still_checking_in_when_the_time_is_up_is_waited_for() {
    let _turn = boot(0x0, &[(0x4, Answer::Slow), (0x5, Answer::Never)]);
    assert_eq!(online_cpu_count(), 9);
    assert_eq!(left_out_lines(), ["[SMP] cpu 5 (affinity 0x5) is left out: it did not check in"]);
    until("it runs", || of(0x4, |core| core.up && core.registered.is_some()));
}

fn index(affinity: u64) -> usize {
    M5.iter().position(|&a| a == affinity).unwrap()
}

#[test]
fn a_core_that_does_not_come_up_is_named_and_left_out() {
    let odd = [
        (0x1, Answer::Never),
        (0x4, Answer::Refused),
        (0x1_0101, Answer::NoController),
        (0x1_0103, Answer::Late),
    ];
    let _turn = boot(0x0, &odd);
    assert_eq!(online_cpu_count(), 6);
    assert!(SAID.lock().unwrap().contains(&"[SMP] online=6 of 10".into()));
    let missing = "it did not check in";
    until("the late cores park", || {
        [0x1_0101, 0x1_0103].iter().all(|&a| of(a, |core| core.parked))
    });
    let said = left_out_lines();
    assert_eq!(said.len(), odd.len(), "each said once: {said:?}");
    assert!(said.contains(&format!("[SMP] cpu 1 (affinity 0x1) is left out: {missing}")));
    assert!(said.contains(&"[SMP] cpu 4 (affinity 0x4) is left out: PSCI CPU_ON refused it".into()));
    assert!(said.contains(&format!("[SMP] cpu 9 (affinity 0x10103) is left out: {missing}")));
    assert!(said.contains(
        &"[SMP] cpu 7 (affinity 0x10101) is left out: the Apple AIC was not brought up on the boot CPU"
            .into()
    ));
    // The rest work without them: a broadcast is sent to those alone, and a
    // core that came late is registered nowhere.
    give(0x0, Order::Broadcast(3));
    let out = |a: u64| odd.iter().any(|o| o.0 == a);
    until("the broadcast arrives", || {
        M5.iter().all(|&a| served(a, 3) == usize::from(a != 0 && !out(a)))
    });
    for (affinity, _) in odd {
        assert!(is_left_out(roster::index_of(affinity).unwrap()));
        of(affinity, |core| assert!(core.registered.is_none() && !core.fast_ipi));
    }
}
