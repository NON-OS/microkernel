// NONOS Operating System (AGPL-3.0-or-later)
//! A CPU told to stop: it serves the shootdown another may wait on, says it
//! never answers again, and halts; and a reschedule goes to a CPU that is up.

use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::atomic::Ordering::SeqCst;

use crate::loop_tests::alike;
use crate::machine::{pending, run_as, start, Stopped, CORES};
use crate::memory::paging::manager::SERVED;
use crate::smp::state::{CPUS_ONLINE, CPU_DESCRIPTORS};
use crate::smp::topology::CoreKind;
use crate::smp::types::CpuState;
use crate::smp::{handle_panic_ipi, handle_stop_ipi, send_reschedule_ipi, Stage};

/// A slot past the model cores: no thread of a machine runs as it.
const SPARE: usize = CORES + 1;

/// `handler` taken by a CPU that is up: whether it halted, and how many
/// shootdown rounds it served first.
fn taken(handler: fn() -> !) -> (bool, usize) {
    let before = SERVED.load(SeqCst);
    CPU_DESCRIPTORS[SPARE].set_state(CpuState::Online);
    run_as(SPARE);
    let end = catch_unwind(AssertUnwindSafe(|| handler())).unwrap_err();
    run_as(0);
    (end.is::<Stopped>(), SERVED.load(SeqCst) - before)
}

#[test]
fn a_stopped_cpu_serves_the_last_round_and_never_answers_again() {
    let _turn = start(alike());
    let online = CPUS_ONLINE.load(SeqCst);
    for (handler, gone) in [(handle_panic_ipi as fn() -> !, 0), (handle_stop_ipi, 1)] {
        let before = CPUS_ONLINE.load(SeqCst);
        assert_eq!(taken(handler), (true, 1));
        assert_eq!(CPU_DESCRIPTORS[SPARE].state(), CpuState::Halted);
        assert!(CPU_DESCRIPTORS[SPARE].state().never_answers());
        assert_eq!(before - CPUS_ONLINE.load(SeqCst), gone);
    }
    CPUS_ONLINE.store(online, SeqCst);
}

#[test]
fn a_cpu_on_its_way_down_may_still_answer() {
    for state in [CpuState::Starting, CpuState::Online, CpuState::GoingOffline] {
        assert!(!state.never_answers(), "{state:?}");
    }
    assert!(CpuState::Offline.never_answers());
}

/// The boot CPU of the model takes no interrupt, so what is sent to it stays.
#[test]
fn a_reschedule_is_sent_to_a_cpu_that_is_up_and_to_no_other() {
    let _turn = start(alike());
    CPU_DESCRIPTORS[0].set_state(CpuState::Halted);
    send_reschedule_ipi(0);
    send_reschedule_ipi(usize::MAX);
    assert!(!pending(0));
    CPU_DESCRIPTORS[0].set_state(CpuState::Online);
    send_reschedule_ipi(0);
    assert!(pending(0));
}

#[test]
fn a_kind_reads_back_and_an_unknown_core_is_woken_as_a_fast_one() {
    let kinds = [CoreKind::Unknown, CoreKind::Performance, CoreKind::Efficiency];
    for (raw, kind) in kinds.into_iter().enumerate() {
        assert_eq!(CoreKind::from_u8(raw as u8), kind);
    }
    assert_eq!(CoreKind::from_u8(0xff), CoreKind::Unknown);
    assert_eq!(kinds.map(CoreKind::letter), [b"?", b"P", b"E"]);
    assert_eq!(kinds.map(CoreKind::wake_pass), [0, 0, 1]);
}

#[test]
fn each_stage_a_cpu_records_reads_back_as_itself() {
    let _turn = start(alike());
    let stages = [
        Stage::Unstarted,
        Stage::ApEntered,
        Stage::LapicArmed,
        Stage::Online,
        Stage::InterruptsOn,
        Stage::Reported,
        Stage::IdleLoop,
        Stage::IdleCheckingQueue,
        Stage::EnteringScheduler,
        Stage::InScheduler,
        Stage::SchedulerIdle,
    ];
    let spare = &CPU_DESCRIPTORS[SPARE];
    for stage in stages {
        spare.set_stage(stage);
        assert_eq!(spare.stage(), stage);
    }
    assert_eq!(Stage::from_u32(u32::MAX), Stage::Unstarted);
    assert!((0..CORES).all(|cpu| CPU_DESCRIPTORS[cpu].get_cpu_id() == cpu as u32));
}
