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

//! The stage few system register and cache operations, at EL2. Each
//! `unsafe` block says what it changes; the order of the steps of the MMU is the
//! Arm ARM (DDI 0487, D8.2 and D7.5).

use core::arch::asm;

/// SCTLR_EL2 MMU, data cache and instruction cache enables: the same
/// bits in either layout E2H selects.
pub const SCTLR_M: u64 = 1 << 0;
pub const SCTLR_C: u64 = 1 << 2;
pub const SCTLR_I: u64 = 1 << 12;

/// Whether HCR_EL2.E2H is set, which changes the layout of TCR_EL2.
pub fn e2h() -> bool {
    let hcr: u64;
    // SAFETY: reading HCR_EL2 at EL2 has no effect.
    unsafe { asm!("mrs {}, hcr_el2", out(reg) hcr, options(nomem, nostack, preserves_flags)) };
    hcr & (1 << 34) != 0
}

/// ID_AA64MMFR0_EL1.PARange.
pub fn pa_range() -> u64 {
    let v: u64;
    // SAFETY: an ID register read has no effect.
    unsafe {
        asm!("mrs {}, id_aa64mmfr0_el1", out(reg) v, options(nomem, nostack, preserves_flags))
    };
    v & 0xf
}

/// The smallest data cache line, from CTR_EL0.DminLine.
fn line() -> u64 {
    let ctr: u64;
    // SAFETY: reading CTR_EL0 has no effect.
    unsafe { asm!("mrs {}, ctr_el0", out(reg) ctr, options(nomem, nostack, preserves_flags)) };
    4 << ((ctr >> 16) & 0xf)
}

/// Invalidate every data cache line of `[start, end)`, so a line left by
/// whoever ran before cannot be hit once caching is on.
pub fn invalidate(start: u64, end: u64) {
    let step = line();
    let mut at = start & !(step - 1);
    while at < end {
        // SAFETY: invalidating a line of memory the stage owns or only reads;
        // memory itself is what the stage last wrote with the MMU off.
        unsafe { asm!("dc ivac, {}", in(reg) at, options(nostack, preserves_flags)) };
        at += step;
    }
    // SAFETY: a barrier.
    unsafe { asm!("dsb sy", options(nostack, preserves_flags)) };
}

/// Clean and invalidate every data cache line of `[start, end)` to the
/// point of coherency, so what was written through the cache is in memory.
pub fn clean(start: u64, end: u64) {
    let step = line();
    let mut at = start & !(step - 1);
    while at < end {
        // SAFETY: cleaning a line changes no memory the stage relies on.
        unsafe { asm!("dc civac, {}", in(reg) at, options(nostack, preserves_flags)) };
        at += step;
    }
    // SAFETY: a barrier.
    unsafe { asm!("dsb sy", options(nostack, preserves_flags)) };
}

/// Turn on the SCTLR_EL2 `bits` (MMU, caches) with these tables and attributes.
///
/// # Safety
/// `ttbr` is a level 0 table mapping, one to one, everything the stage runs
/// from and touches, and every range read while on was invalidated first.
pub unsafe fn on(ttbr: u64, tcr: u64, mair: u64, bits: u64) {
    unsafe {
        asm!(
            "tlbi alle2",
            "dsb ish",
            "isb",
            "msr mair_el2, {mair}",
            "msr tcr_el2, {tcr}",
            "msr ttbr0_el2, {ttbr}",
            "isb",
            "mrs {s}, sctlr_el2",
            "orr {s}, {s}, {bits}",
            "msr sctlr_el2, {s}",
            "isb",
            mair = in(reg) mair,
            tcr = in(reg) tcr,
            ttbr = in(reg) ttbr,
            bits = in(reg) bits,
            s = out(reg) _,
            options(nostack),
        )
    };
}

/// Turn the MMU and caches off again.
///
/// # Safety
/// Everything written while on that is read after was cleaned with `clean`.
pub unsafe fn off() {
    unsafe {
        asm!(
            "mrs {s}, sctlr_el2",
            "bic {s}, {s}, {bits}",
            "msr sctlr_el2, {s}",
            "isb",
            "ic iallu",
            "tlbi alle2",
            "dsb sy",
            "isb",
            bits = in(reg) SCTLR_M | SCTLR_C | SCTLR_I,
            s = out(reg) _,
            options(nostack),
        )
    };
}

/// Enter the kernel by the arm64 boot protocol, as the UEFI loader does
/// (nonos-bootloader/src/arch/aarch64/asm/enter_kernel.S): every exception
/// masked, x0 the device tree, x1 the loader handoff (handoff_write.rs), x2
/// and x3 zero, at the EL the stage runs at (EL2), whose kernel `_start`
/// drops to EL1 itself.
///
/// # Safety
/// The MMU and caches are off (`off`), everything the kernel reads before
/// its own MMU is on was cleaned to the point of coherency, `entry` is the
/// the physical entry of placed image, `fdt` the kernel tree and `handoff`
/// the record `handoff_write::write` returned.
pub unsafe fn enter(entry: u64, fdt: u64, handoff: u64) -> ! {
    unsafe {
        asm!(
            "msr daifset, #0xf",
            "mov x2, xzr",
            "mov x3, xzr",
            "dsb sy",
            "isb",
            "br x4",
            // x4, not a register the lines above zero.
            in("x4") entry,
            in("x0") fdt,
            in("x1") handoff,
            options(noreturn, nostack),
        )
    };
}
