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

//! Reads of the physical (CNTPCT_EL0) and virtual (CNTVCT_EL0) counters.

use core::arch::asm;

pub fn current_count() -> u64 {
    let count: u64;
    // SAFETY: an MRS of CNTPCT_EL0, readable at EL1; the read changes no state.
    unsafe {
        asm!("mrs {}, cntpct_el0", out(reg) count);
    }
    count
}

pub fn virtual_count() -> u64 {
    let count: u64;
    // SAFETY: an MRS of CNTVCT_EL0, readable at EL1; the read changes no state.
    unsafe {
        asm!("mrs {}, cntvct_el0", out(reg) count);
    }
    count
}
