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

//! CNTKCTL_EL1: lets EL0 read the physical and virtual counters.

use core::arch::asm;

pub(super) fn enable_timer_access() {
    // SAFETY: EL1 sets CNTKCTL_EL1 EL0PCTEN and EL0VCTEN, letting EL0 read
    // the counters (as a vDSO clock does); x0 is declared clobbered and no
    // memory is touched.
    unsafe {
        asm!(
            "mrs x0, cntkctl_el1",
            "orr x0, x0, #3",
            "msr cntkctl_el1, x0",
            out("x0") _,
            options(nostack)
        );
    }
}
