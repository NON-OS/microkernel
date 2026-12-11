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

//! The EL2 state iBoot handed over, said on the panel before caching goes
//! on, so a stall there is read off one photograph: the exception level,
//! SCTLR_EL2, HCR_EL2 and ID_AA64MMFR0_EL1 (the granules and PA range the
//! map relies on). Architected registers only; nothing is written.

use core::arch::asm;

use crate::fbcon::Console;

pub(super) fn say(c: &mut Console) {
    let (el, sctlr, hcr, mmfr0): (u64, u64, u64, u64);
    // SAFETY: reading these registers at EL2 has no effect.
    unsafe {
        asm!("mrs {}, CurrentEL", out(reg) el, options(nomem, nostack, preserves_flags));
        asm!("mrs {}, sctlr_el2", out(reg) sctlr, options(nomem, nostack, preserves_flags));
        asm!("mrs {}, hcr_el2", out(reg) hcr, options(nomem, nostack, preserves_flags));
        asm!("mrs {}, id_aa64mmfr0_el1", out(reg) mmfr0, options(nomem, nostack, preserves_flags));
    }
    c.write(b"EL");
    c.dec(el >> 2 & 3);
    c.write(b", SCTLR ");
    c.hex(sctlr);
    c.write(b", HCR ");
    c.hex(hcr);
    c.write(b", MMFR0 ");
    c.hex(mmfr0);
    c.write(b"\n");
}
