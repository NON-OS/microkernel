// NONOS Operating System (AGPL-3.0-or-later)
//! An idle CPU putting its tick off and taking it back, by the code of the
//! kernel on a model timer.

use crate::bench::{ARMED, COMPARE, CPU, HZ, IDLE_TICKS, LEAVING, NOW, SETTLED};
use crate::rest::{fired, rest, resume};

const MS: u64 = HZ / 1_000;
const TICK: u64 = 10 * MS;
const HANDLER: &str = include_str!("../../../src/arch/aarch64/timer/preemption/handler.rs");

/// CPU 3 at 5 s, its next tick 4 ms away.
fn world() -> u64 {
    CPU.set(3);
    NOW.set(5 * HZ);
    COMPARE.set(5 * HZ + 4 * MS);
    COMPARE.get()
}

#[test]
fn a_cpu_woken_early_ticks_on_as_if_it_had_not_rested() {
    let due = world();
    rest();
    assert_eq!(COMPARE.get(), 5 * HZ + 100 * MS);
    NOW.set(NOW.get() + MS);
    resume();
    assert_eq!((COMPARE.get(), IDLE_TICKS.get(), SETTLED.get()), (due, 0, true));
}

#[test]
fn the_ticks_slept_through_are_idle_time_and_the_grid_is_kept() {
    let due = world();
    rest();
    NOW.set(due + 3 * TICK + 1);
    resume();
    assert_eq!((IDLE_TICKS.get(), COMPARE.get()), (4, due + 4 * TICK));
    resume();
    assert_eq!((IDLE_TICKS.get(), COMPARE.get()), (4, due + 4 * TICK), "counted once");
}

#[test]
fn a_rest_to_its_end_leaves_the_last_tick_to_the_handler() {
    let due = world();
    rest();
    NOW.set(COMPARE.get());
    fired();
    let all = (NOW.get() - due) / TICK + 1;
    assert_eq!(IDLE_TICKS.get(), all - 1);
    COMPARE.set(NOW.get() + TICK);
    resume();
    assert_eq!((IDLE_TICKS.get(), COMPARE.get()), (all - 1, NOW.get() + TICK));
}

#[test]
fn the_boot_cpu_a_cpu_leaving_a_pid_and_one_with_no_timer_keep_their_tick() {
    let due = world();
    CPU.set(0);
    rest();
    assert_eq!(COMPARE.get(), due, "the boot CPU counts the clock");
    CPU.set(3);
    LEAVING.set(true);
    rest();
    assert_eq!(COMPARE.get(), due, "the pid being left is claimable at the next tick");
    LEAVING.set(false);
    ARMED.set(false);
    rest();
    assert_eq!(COMPARE.get(), due);
}

#[test]
fn a_tick_already_due_is_not_put_off() {
    let due = world();
    NOW.set(due);
    rest();
    assert_eq!(COMPARE.get(), due);
}

#[test]
fn the_handler_settles_the_rest_before_it_arms_the_next_tick() {
    let settle = HANDLER.find("super::rest::fired();").expect("the rest is never settled");
    assert!(settle < HANDLER.find("set_timer(TICK_PERIOD_NS);").unwrap());
}
