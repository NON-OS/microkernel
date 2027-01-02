// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! The preemption tick: rearms the timer for the next 10 ms period, runs the
//! tick of the scheduler and wakes the sleepers whose deadline has passed.

use crate::arch::aarch64::exceptions::say_run_again;
use crate::arch::aarch64::timer::set_timer;
use crate::interrupts::timer::{clock, tick_count};
use crate::process::scheduler::preemption::tick;

pub(super) const TICK_PERIOD_NS: u64 = 10_000_000;
const TICKS_PER_MINUTE: u64 = 60_000_000_000 / TICK_PERIOD_NS;

pub(super) fn timer_tick(_intid: u32) {
    super::rest::fired();
    set_timer(TICK_PERIOD_NS);
    // Only the boot CPU keeps the clock of the machine, and counts before
    // the tick is charged, as on x86_64 (interrupts::timer::clock).
    let counts = crate::arch::aarch64::cpu::id::cpu_id() == 0;
    if counts {
        clock::advance();
    }
    tick();
    // The periodic tick is also when a timed sleep ends (arch::wake_timer):
    // a sleeper past its deadline wakes here, and one that outranks what
    // runs switches in at the return to EL0 (exceptions::handlers::el0_return).
    crate::interrupts::timer::wake_due();
    if !counts {
        return;
    }
    clock::paced_work();
    // A line for the first tick and the hundredth, a second on at 100 Hz:
    // on the panel, proof the timer interrupt reaches the kernel and keeps
    // coming. The serial lock masks interrupts, so this tick never waits
    // on a line its own CPU is writing.
    match tick_count() {
        1 => crate::sys::boot_log::ok("TICK", "first preemption tick on the boot CPU"),
        100 => {
            crate::sys::boot_log::ok("TICK", "100 preemption ticks, 1 s at 100 Hz");
            say_run_again(false);
        }
        ticks if ticks % TICKS_PER_MINUTE == 0 => say_run_again(true),
        _ => {}
    }
}
