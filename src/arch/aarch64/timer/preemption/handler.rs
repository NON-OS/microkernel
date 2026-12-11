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

use crate::arch::aarch64::timer::set_timer;
use crate::process::scheduler::preemption::tick;

pub(super) const TICK_PERIOD_NS: u64 = 10_000_000;

pub(super) fn timer_tick(_intid: u32) {
    set_timer(TICK_PERIOD_NS);
    tick();
    // The periodic tick is also when a timed sleep ends (arch::wake_timer):
    // a sleeper past its deadline wakes here, and one that outranks what
    // runs switches in at the return to EL0 (exceptions::handlers::el0_return).
    crate::interrupts::timer::wake_due();
}
