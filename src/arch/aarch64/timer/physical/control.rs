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

//! CNTP_CTL_EL0 writes: enabling, disabling and masking the physical timer.

use core::arch::asm;

use super::PhysicalTimer;

/// Writes `ctl` (ENABLE bit 0, IMASK bit 1) to CNTP_CTL_EL0.
#[inline]
fn write_ctl(ctl: u64) {
    // SAFETY: the timer control register is this CPU, writable at
    // EL1; it starts, stops or masks the timer and touches no memory.
    unsafe { asm!("msr cntp_ctl_el0, {}", in(reg) ctl, options(nostack)) }
}

impl PhysicalTimer {
    pub fn enable() {
        write_ctl(1);
    }

    pub fn disable() {
        write_ctl(0);
    }

    pub fn mask_interrupt() {
        write_ctl(0b11);
    }

    pub fn unmask_interrupt() {
        write_ctl(1);
    }
}
