// NONOS Operating System (AGPL-3.0-or-later)
//! A timed sleep ends on aarch64: its timer is periodic (arch::wake_timer),
//! so the tick itself must wake the sleepers past their deadline, as the
//! x86_64 timer path does. Without it a timed IPC wait blocks for good.

use crate::source::{code, order};

#[test]
fn the_aarch64_tick_wakes_the_sleepers_past_their_deadline() {
    let handler = code("../../src/arch/aarch64/timer/preemption/handler.rs");
    order(
        &handler,
        &["set_timer(TICK_PERIOD_NS);", "tick();", "crate::interrupts::timer::wake_due();"],
    );
}

#[test]
fn wake_due_sweeps_the_sleepers_and_the_deferred_wakes() {
    let tick = code("../../src/interrupts/timer/tick.rs");
    order(
        &tick,
        &[
            "pub fn wake_due() {",
            "check_sleeping_processes();",
            "drain_deferred();",
            "wake_check();",
        ],
    );
    order(&tick, &["pub fn on_wake_interrupt() {", "wake_due();", "switch_if_due();"]);
}
