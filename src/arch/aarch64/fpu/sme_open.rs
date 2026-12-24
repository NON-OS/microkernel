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

//! Letting EL1 use SME (CPACR_EL1.SMEN), and asking for the longest
//! streaming vector up to a bound: `SMCR_LEN_M5` asks for 512 bits, the
//! those of M5. Until `open` runs, SME instructions trap at EL0 and EL1 alike.

use core::arch::asm;

extern "C" {
    fn aarch64_sme_svl() -> u64;
}

const CPACR_SMEN: u64 = 0b11 << 24;
/// SMCR_EL1.LEN asks for (LEN + 1) * 128 bits; the core grants at most its
/// own. 3 is 512 bits.
pub const SMCR_LEN_M5: u64 = 3;

/// ID_AA64SMFR0_EL1: SMEver in bits 59:56, FEAT_SME_FA64 in bit 63.
pub(super) fn smfr0() -> u64 {
    let v: u64;
    // SAFETY: an EL1 read of an ID register, which has no side effect and
    // reads as zero on a core without SME.
    unsafe { asm!("mrs {}, s3_0_c0_c4_5", out(reg) v, options(nomem, nostack, preserves_flags)) };
    v
}

/// SMCR_ELx.EZT0 on a core with SME2 (SMEver at least 1): without it a ZT0
/// move traps, at EL1 too.
fn ezt0() -> u64 {
    if (smfr0() >> 56) & 0xf >= 1 {
        1 << 30
    } else {
        0
    }
}

/// `ask`, and the line that says what was granted at the first open.
///
/// # Safety
/// As `ask`.
pub unsafe fn open(len: u64) -> usize {
    // SAFETY: this fn has the contract of `ask`.
    let svl = unsafe { ask(len) };
    SAID.call_once(|| say_granted(svl));
    svl
}

/// Let EL1 use SME, with SMCR_EL1.LEN at `len` and EZT0 on an SME2 core;
/// then the granted SVL.
///
/// # Safety
/// The core has SME (ID_AA64PFR1_EL1.SME at least 1) and EL2, if any,
/// does not trap it.
pub(super) unsafe fn ask(len: u64) -> usize {
    // SAFETY: EL1 sets its own CPACR_EL1.SMEN; the ISB orders it before the
    // SMCR_EL1 write and RDSVL, which would trap without it.
    unsafe {
        asm!("mrs {t}, cpacr_el1", "orr {t}, {t}, {s}", "msr cpacr_el1, {t}", "isb",
            t = out(reg) _, s = in(reg) CPACR_SMEN, options(nostack));
        asm!("msr S3_0_C1_C2_6, {}", "isb", in(reg) (len & 0xf) | ezt0(), options(nostack));
        aarch64_sme_svl() as usize
    }
}

static SAID: spin::Once = spin::Once::new();

/// Trap SME again at EL0 and EL1. Until tasks' SME state is switched with
/// them, SME stays shut outside the code that moves it.
///
/// # Safety
/// SME is open and the SVCR is 0: no streaming mode and ZA off, so no
/// state is left in registers that would then trap.
pub unsafe fn close() {
    // SAFETY: EL1 clears its own CPACR_EL1.SMEN; with the SVCR 0 (this fn
    // contract) nothing live is cut off, and later SME use traps.
    unsafe {
        asm!("mrs {t}, cpacr_el1", "bic {t}, {t}, {s}", "msr cpacr_el1, {t}", "isb",
            t = out(reg) _, s = in(reg) CPACR_SMEN, options(nostack));
    }
}

/// Whether SME holds live state on this CPU: open, with streaming mode or
/// ZA on. A powerdown keeps neither ZA nor the streaming registers, so an
/// idle state that loses them is not entered then (idle_states/allow.rs).
pub(crate) fn live_here() -> bool {
    let cpacr: u64;
    // SAFETY: EL1 reads its own CPACR_EL1; the read changes no state.
    unsafe { asm!("mrs {}, cpacr_el1", out(reg) cpacr, options(nomem, nostack)) };
    // SAFETY: SMEN is open (checked first), so reading SVCR does not trap.
    cpacr & CPACR_SMEN == CPACR_SMEN && unsafe { super::sme::svcr() } & 0b11 != 0
}

/// SMCR_EL1 as the core holds it; the caller has opened SME.
fn smcr() -> u64 {
    let v: u64;
    // SAFETY: the caller has just opened SME (CPACR_EL1.SMEN 0b11), so the
    // SMCR_EL1 read does not trap, and it changes no state.
    unsafe { asm!("mrs {}, S3_0_C1_C2_6", out(reg) v, options(nomem, nostack, preserves_flags)) };
    v
}

/// The line said once, at the first open, so a runner or the M5 run can
/// check what the core holds: "[SME] svl=<bytes> ezt0=<0|1> smever=<n>",
/// read back from SMCR_EL1 and ID_AA64SMFR0_EL1 rather than from what was
/// asked for.
fn say_granted(svl: usize) {
    let (smcr, smfr0): (u64, u64) = (smcr(), smfr0());
    crate::sys::serial::Line::new()
        .str(b"[SME] svl=")
        .dec(svl as u64)
        .str(b" ezt0=")
        .dec((smcr >> 30) & 1)
        .str(b" smever=")
        .dec((smfr0 >> 56) & 0xf)
        // FEAT_SME_FA64: whether the whole A64 set, FP/SIMD moves among it,
        // is legal in streaming mode; a step that moves Q there needs it.
        .str(b" fa64=")
        .dec(smfr0 >> 63)
        .end();
}
