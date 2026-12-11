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

//! Bring-up state of SCTLR_EL1: SA0, UCT and UCI set, WXN clear, EnTP2 where
//! SME is in use. M, C and I are left for the MMU enable.

use core::arch::asm;

/// Put SCTLR_EL1 into the state the rest of bring-up expects.
///
/// Deliberately leaves M, C and I alone. Translation and the caches come on
/// together in `mmu::control::enable_mmu`, once TTBR and TCR are loaded and the
/// tables describe the image. Setting M here faults on the next instruction
/// fetch, and with no tables loaded the fetch of the vector faults too, so the
/// machine hangs with nothing on the console to say why.
///
/// SA0 keeps stack alignment checked at EL0. UCI lets EL0 issue the cache
/// maintenance it is permitted, and UCT lets it read CTR_EL0 for the line
/// size to step by: a driver capsule cleans its DMA buffers itself on a
/// part whose devices do not snoop. WXN is cleared because write implying
/// execute-never belongs in the tables, stated per mapping, not as one global
/// switch that the page attributes then have to work around.
pub(super) fn configure_sctlr() {
    const SCTLR_SA0: u64 = 1 << 4;
    const SCTLR_UCT: u64 = 1 << 15;
    const SCTLR_WXN: u64 = 1 << 19;
    const SCTLR_UCI: u64 = 1 << 26;

    let mut sctlr: u64;
    // SAFETY: SCTLR_EL1 is readable and writable at EL1. None of the bits
    // touched here affect translation, which is still off.
    unsafe {
        asm!("mrs {}, sctlr_el1", out(reg) sctlr, options(nostack));
    }
    sctlr |= SCTLR_SA0 | SCTLR_UCT | SCTLR_UCI;
    sctlr &= !SCTLR_WXN;
    // EnTP2: EL0 reaches TPIDR2_EL0, which the SME ABI needs and each task
    // then has its own of (fpu/sme_tpidr2.rs).
    if crate::arch::aarch64::fpu::sme_tpidr2::in_use() {
        sctlr |= 1 << 60;
    }
    // SAFETY: the value just read, with SA0, UCT and UCI set (EL0 stack
    // alignment checks, EL0 access to CTR_EL0 and cache maintenance) and WXN
    // clear; translation is still off, so none of it changes what any
    // access maps to. The ISB orders the write.
    unsafe {
        asm!("msr sctlr_el1, {}", in(reg) sctlr, options(nostack));
        asm!("isb", options(nostack));
    }
}
