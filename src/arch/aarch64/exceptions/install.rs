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

//! Points VBAR_EL1 at the EL1 vector table of the kernel.

use core::arch::asm;

use crate::arch::aarch64::asm::vectors_el1_addr;

pub fn install_vbar_el1() {
    let vbar = vectors_el1_addr();

    // SAFETY: VBAR_EL1 takes the address of the EL1 vector of the kernel
    // table, 2 KiB aligned in its text; the ISB makes later exceptions use
    // it. No memory is touched.
    unsafe {
        asm!(
            "msr vbar_el1, {0}",
            "isb",
            in(reg) vbar,
            options(nostack),
        );
    }
}
