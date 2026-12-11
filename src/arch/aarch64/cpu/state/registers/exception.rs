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

//! Reads of the EL1 exception registers: SPSR_EL1, ELR_EL1, ESR_EL1 and
//! FAR_EL1.

use core::arch::asm;

pub fn read_spsr_el1() -> u64 {
    let value: u64;
    // SAFETY: an MRS of SPSR_EL1, readable at EL1; the read changes no state.
    unsafe {
        asm!("mrs {}, spsr_el1", out(reg) value, options(nostack));
    }
    value
}

pub fn read_elr_el1() -> u64 {
    let value: u64;
    // SAFETY: an MRS of ELR_EL1, readable at EL1; the read changes no state.
    unsafe {
        asm!("mrs {}, elr_el1", out(reg) value, options(nostack));
    }
    value
}

pub fn read_esr_el1() -> u64 {
    let value: u64;
    // SAFETY: an MRS of ESR_EL1, readable at EL1; the read changes no state.
    unsafe {
        asm!("mrs {}, esr_el1", out(reg) value, options(nostack));
    }
    value
}

pub fn read_far_el1() -> u64 {
    let value: u64;
    // SAFETY: an MRS of FAR_EL1, readable at EL1; the read changes no state.
    unsafe {
        asm!("mrs {}, far_el1", out(reg) value, options(nostack));
    }
    value
}
