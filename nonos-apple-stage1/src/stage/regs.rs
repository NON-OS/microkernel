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
//! on, so a stall there is read off the panel at once: the exception level,
//! SCTLR_EL2, HCR_EL2 and ID_AA64MMFR0_EL1 (the granules and PA range the
//! map relies on). Then Apple SPRR, which reinterprets page permissions
//! once the MMU is on: on the M5 the MMU went on and nothing ran after, not
//! even the exception report. SPRR_CONFIG_EL1 (s3_6_c15_c1_0, enable bit 0,
//! lock bit 1, m1n1 cpu_regs.h) is said and, when enabled and not locked,
//! cleared, so the map is read by the Arm rules alone. A trap here comes
//! with the MMU still off, so the exception report draws it.

use core::arch::asm;

use crate::fbcon::Console;

const SPRR_EN: u64 = 1;
const SPRR_LOCKED: u64 = 1 << 1;

/// On an Apple core, turn SPRR off when iBoot left it on and unlocked.
pub(super) fn sprr_off(con: &mut Option<Console>) {
    let (midr, was, gxf, now): (u64, u64, u64, u64);
    // SAFETY: reading MIDR_EL1 has no effect.
    unsafe { asm!("mrs {}, midr_el1", out(reg) midr, options(nomem, nostack, preserves_flags)) };
    // Apple implements SPRR; another CPU (QEMU) would trap on the register.
    if midr >> 24 & 0xff != 0x61 {
        return;
    }
    // SAFETY: reading SPRR_CONFIG_EL1 and GXF_CONFIG_EL1 at EL2 has no effect.
    unsafe {
        asm!("mrs {}, s3_6_c15_c1_0", out(reg) was, options(nomem, nostack, preserves_flags));
        asm!("mrs {}, s3_6_c15_c1_2", out(reg) gxf, options(nomem, nostack, preserves_flags));
    }
    if was & SPRR_EN != 0 && was & SPRR_LOCKED == 0 {
        // SAFETY: the MMU is off, so no translation reads SPRR yet; clearing
        // the enable leaves the page permissions to the Arm rules.
        unsafe { asm!("msr s3_6_c15_c1_0, {}", "isb", in(reg) 0u64, options(nostack)) };
    }
    // SAFETY: as above, a read.
    unsafe { asm!("mrs {}, s3_6_c15_c1_0", out(reg) now, options(nomem, nostack)) };
    if let Some(c) = con {
        c.write(b"SPRR ");
        c.hex(was);
        c.write(b" -> ");
        c.hex(now);
        c.write(b", GXF ");
        c.hex(gxf);
        c.write(b"\n");
    }
}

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

/// Say the map about to go live, while the panel is still written with the
/// MMU off: where Normal ends, where the stage, its stack and the tables are.
pub(super) fn map_line(
    con: &mut Option<Console>,
    normal: u64,
    base: u64,
    end: u64,
    l0: u64,
    tcr: u64,
) {
    let sp: u64;
    // SAFETY: reading the stack pointer has no effect.
    unsafe { asm!("mov {}, sp", out(reg) sp, options(nomem, nostack, preserves_flags)) };
    let Some(c) = con else { return };
    let words: [(&[u8], u64); 6] = [
        (b"Normal to ", normal),
        (b", stage ", base),
        (b"..", end),
        (b", SP ", sp),
        (b", L0 ", l0),
        (b", TCR ", tcr),
    ];
    for (name, v) in words {
        c.write(name);
        c.hex(v);
    }
    c.write(b"\n");
}

/// Say one step of turning the MMU on, and clean it out to the panel.
pub(super) fn step(con: &mut Option<Console>, what: &[u8]) {
    if let Some(c) = con {
        c.write(what);
    }
    super::report::show(con);
}
