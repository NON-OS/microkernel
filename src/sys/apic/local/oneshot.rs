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

//! The local APIC timer of this CPU in one-shot mode: armed for one interrupt at
//! a time, each the next thing due, the scheduler tick or a sleeper
//! deadline (arch::x86_64::interrupt::apic::preemption::wake_timer).

use crate::sys::serial;

use super::constants::{LAPIC_LVT_TIMER, LAPIC_TIMER_DIV, LAPIC_TIMER_INIT, TIMER_VECTOR};
use super::init::init_local_apic;
use super::regs::lapic_write_raw;
use super::state::LAPIC_INIT;

/// Puts the timer in one-shot mode on the timer vector, divided by 16 as
/// the calibration counted it, and returns its rate in ticks per
/// millisecond; 0 when the timer could not be calibrated and so cannot be
/// armed for a time, and is left as it was.
pub fn setup_oneshot() -> u64 {
    if !LAPIC_INIT.load(core::sync::atomic::Ordering::Relaxed) {
        init_local_apic();
    }
    let ticks_per_ms = crate::sys::apic::local_calibrate::calibrate_lapic_ticks_per_ms();
    if ticks_per_ms == 0 {
        return 0;
    }
    let mut l = serial::Line::new();
    l.str(b"[APIC] wake timer (one-shot): ").dec(ticks_per_ms).str(b" ticks per millisecond");
    l.end();
    // SAFETY: the local APIC is initialised above and mapped for this CPU;
    // these are its own timer registers, written with interrupts as the
    // caller has them, and only the code of this CPU touches its own APIC.
    unsafe {
        lapic_write_raw(LAPIC_TIMER_DIV, 0x03);
        lapic_write_raw(LAPIC_LVT_TIMER, TIMER_VECTOR as u32);
    }
    ticks_per_ms
}

/// Arms the timer of this CPU to fire once after `count` ticks, replacing any
/// count it was armed with.
pub fn arm_oneshot(count: u32) {
    // SAFETY: the timer register of the local APIC of this CPU, which
    // `setup_oneshot` put in one-shot mode; a write restarts the count.
    unsafe {
        lapic_write_raw(LAPIC_TIMER_INIT, count);
    }
}
