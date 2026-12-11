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

//! CNTP_CTL_EL0 reads: whether the physical timer has fired (ISTATUS) and
//! whether it is armed (ENABLE set, IMASK clear).

use core::arch::asm;

use super::PhysicalTimer;

impl PhysicalTimer {
    pub fn is_pending() -> bool {
        let ctl: u64;
        // SAFETY: an MRS of CNTP_CTL_EL0, readable at EL1; the read changes no state.
        unsafe {
            asm!("mrs {}, cntp_ctl_el0", out(reg) ctl);
        }
        (ctl & (1 << 2)) != 0
    }

    /// ENABLE set and IMASK clear in CNTP_CTL_EL0: the compare value is a
    /// deadline this CPU will be interrupted at.
    pub fn is_armed() -> bool {
        let ctl: u64;
        // SAFETY: an MRS of CNTP_CTL_EL0, readable at EL1; the read changes no state.
        unsafe {
            asm!("mrs {}, cntp_ctl_el0", out(reg) ctl);
        }
        ctl & 0b11 == 0b01
    }
}
