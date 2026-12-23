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

//! CNTKCTL_EL1: lets EL0 read the physical and virtual counters, and nothing
//! else of the timer.

use core::arch::asm;

/// EL0PCTEN and EL0VCTEN: EL0 reads the counters, as a vDSO clock does.
const EL0_COUNTERS: u64 = 0b11;

pub(super) fn enable_timer_access() {
    // Written whole: its reset value is UNKNOWN (DDI 0487, CNTKCTL_EL1), and
    // EL0PTEN or EL0VTEN left set would hand EL0 the timer that ticks here.
    // SAFETY: EL1 sets its own CNTKCTL_EL1; no memory is touched.
    unsafe { asm!("msr cntkctl_el1, {}", "isb", in(reg) EL0_COUNTERS, options(nostack)) };
}
