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

//! CNTP_CVAL_EL0: the absolute compare value of the physical timer.

use core::arch::asm;

use super::PhysicalTimer;

impl PhysicalTimer {
    pub fn set_compare_value(value: u64) {
        // SAFETY: CNTP_CVAL_EL0 only sets the compare value of the physical timer; it touches no memory.
        unsafe {
            asm!("msr cntp_cval_el0, {}", in(reg) value);
        }
    }

    pub fn get_compare_value() -> u64 {
        let cval: u64;
        // SAFETY: an MRS of CNTP_CVAL_EL0, readable at EL1; the read changes no state.
        unsafe {
            asm!("mrs {}, cntp_cval_el0", out(reg) cval);
        }
        cval
    }
}
