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

//! SCTLR_EL1.TCF and TCF0: how a tag check fault is reported at EL1 and EL0,
//! written only with FEAT_MTE2.

use core::arch::asm;

use crate::arch::aarch64::cpu::features::{has_feature, CpuFeature};

use super::mode::MteMode;

/// Sets how a tag mismatch is reported at EL1 and EL0 (SCTLR_EL1.TCF and
/// TCF0). The fields exist with FEAT_MTE2; elsewhere nothing is written.
pub fn set_mte_mode(mode: MteMode) {
    if has_feature(CpuFeature::Mte2) {
        let tcf = mode.tcf();
        let mut sctlr = read_sctlr();
        sctlr &= !(0b11 << 40);
        sctlr |= tcf << 40;
        sctlr &= !(0b11 << 38);
        sctlr |= tcf << 38;
        write_sctlr(sctlr);
    }
}

pub fn mte_enabled() -> bool {
    has_feature(CpuFeature::Mte)
}

fn read_sctlr() -> u64 {
    let sctlr: u64;
    // SAFETY: an MRS of SCTLR_EL1, readable at EL1; the read changes no state.
    unsafe {
        asm!("mrs {}, sctlr_el1", out(reg) sctlr);
    }
    sctlr
}

/// Only set_mte_mode calls it, with the value read just before and only
/// TCF and TCF0 changed.
fn write_sctlr(sctlr: u64) {
    // SAFETY: EL1 writes its own SCTLR_EL1 with every bit as read except
    // TCF and TCF0, which choose how a tag check fault is reported; a fault
    // is a synchronous exception, not undefined behaviour. The ISB orders it.
    unsafe {
        asm!("msr sctlr_el1, {}", "isb", in(reg) sctlr);
    }
}
