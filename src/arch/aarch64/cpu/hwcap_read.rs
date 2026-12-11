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

//! The ID registers of this core, for hwcap.rs. Every one is readable at EL1 on
//! any ARMv8.0 core, an ID register of a feature the core lacks reading as
//! zero (SMFR0 without SME), so the reads never trap.

use core::arch::asm;

use super::hwcap::IdRegs;

macro_rules! id {
    ($name:literal) => {{
        let v: u64;
        // SAFETY: an EL1 read of an ID register, which has no side effect
        // and is defined on every ARMv8 core (reads as zero when absent).
        unsafe { asm!(concat!("mrs {}, ", $name), out(reg) v, options(nomem, nostack, preserves_flags)) };
        v
    }};
}

pub fn read() -> IdRegs {
    IdRegs {
        pfr0: id!("id_aa64pfr0_el1"),
        pfr1: id!("id_aa64pfr1_el1"),
        isar0: id!("id_aa64isar0_el1"),
        isar1: id!("id_aa64isar1_el1"),
        isar2: id!("s3_0_c0_c6_2"),
        mmfr0: id!("id_aa64mmfr0_el1"),
        mmfr2: id!("s3_0_c0_c7_2"),
        smfr0: id!("s3_0_c0_c4_5"),
    }
}
