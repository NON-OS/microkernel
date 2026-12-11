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

//! Preemption tick install: on the boot CPU registers `timer_tick` for the
//! timer IRQ and starts a 100 Hz LAPIC timer, one-shot through `wake_timer`
//! or periodic when uncalibrated; APs only start their own timer.

use crate::arch::x86_64::idt::register_irq_handler;
use crate::sys::apic::vectors::IRQ_TIMER;
use crate::sys::apic::{setup_timer, stop_timer};

use super::tick_handler::timer_tick;

// 10 ms slice. Lines up with scheduler::preemption::tick per-tick
// decrement of CURRENT_TIME_SLICE.
const TICK_HZ: u32 = 100;

// BSP path. Registers the IRQ-0 handler in the global IDT table and
// programs the LAPIC timer of this CPU. APs reuse the registered handler
// and only program their own LAPIC via `install_on_ap`.
pub fn install_on_bsp() -> Result<(), &'static str> {
    register_irq_handler(IRQ_TIMER, timer_tick).map_err(|_| "irq registration failed")?;
    start_timer();
    Ok(())
}

pub fn install_on_ap() {
    start_timer();
}

// One-shot, armed for each tick and for sleepers' deadlines between ticks
// (wake_timer); periodic when the timer of this CPU could not be calibrated.
fn start_timer() {
    if !super::wake_timer::start(TICK_HZ) {
        setup_timer(TICK_HZ);
    }
}

pub fn disable() {
    stop_timer();
}
