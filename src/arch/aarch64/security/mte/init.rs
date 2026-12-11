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

//! MTE setup at EL1 with FEAT_MTE2: TBI0 and TBI1 in TCR_EL1, ATA in
//! SCTLR_EL1, and the GCR_EL1 tags IRG may generate.

use core::arch::asm;

use crate::arch::aarch64::cpu::features::{has_feature, CpuFeature};

pub fn init_mte() {
    // Everything below is EL1 state: the TCR tag-checking bits, SCTLR.ATA and
    // GCR_EL1. All three arrive with FEAT_MTE2, so a part reporting plain MTE,
    // which is EL0 instructions and nothing else, must not come through here.
    if has_feature(CpuFeature::Mte2) {
        configure_tcr_mte();
        configure_sctlr_mte();
        configure_gcr();
    }
}

fn configure_tcr_mte() {
    let tcr = read_tcr() | (1 << 37) | (1 << 38);
    // SAFETY: EL1 writes its own TCR_EL1; TBI0/TBI1 (bits 37, 38) only make
    // translation ignore the top address byte, so every address already in
    // use translates as before. The ISB orders it before later accesses.
    unsafe {
        asm!("msr tcr_el1, {}", "isb", in(reg) tcr);
    }
}

fn configure_sctlr_mte() {
    let sctlr = read_sctlr() | (1 << 43);
    // SAFETY: EL1 writes its own SCTLR_EL1; ATA (bit 43) only allows EL1 to
    // use tag instructions, present with FEAT_MTE2 (checked by init_mte).
    // Whether a tag mismatch faults is that of TCF, not changed here.
    unsafe {
        asm!("msr sctlr_el1, {}", "isb", in(reg) sctlr);
    }
}

fn configure_gcr() {
    let gcr: u64 = 0xFFFF << 1;
    // SAFETY: GCR_EL1 exists with FEAT_MTE2 (checked by init_mte) and only
    // picks which tags IRG may generate; it touches no memory.
    unsafe {
        asm!("msr gcr_el1, {}", "isb", in(reg) gcr);
    }
}

fn read_tcr() -> u64 {
    let tcr: u64;
    // SAFETY: EL1 reads its own TCR_EL1; the read changes no state.
    unsafe {
        asm!("mrs {}, tcr_el1", out(reg) tcr);
    }
    tcr
}

fn read_sctlr() -> u64 {
    let sctlr: u64;
    // SAFETY: EL1 reads its own SCTLR_EL1; the read changes no state.
    unsafe {
        asm!("mrs {}, sctlr_el1", out(reg) sctlr);
    }
    sctlr
}
