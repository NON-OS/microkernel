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

//! CNTP_TVAL_EL0: the signed countdown of the physical timer.

use core::arch::asm;

use super::PhysicalTimer;

impl PhysicalTimer {
    pub fn set_tval(tval: i32) {
        // SAFETY: CNTP_TVAL_EL0 only sets the countdown of the physical timer; it touches no memory.
        unsafe {
            asm!("msr cntp_tval_el0, {}", in(reg) tval as u64);
        }
    }

    pub fn get_tval() -> i32 {
        let tval: u64;
        // SAFETY: an MRS of CNTP_TVAL_EL0, readable at EL1; the read changes no state.
        unsafe {
            asm!("mrs {}, cntp_tval_el0", out(reg) tval);
        }
        tval as i32
    }
}
