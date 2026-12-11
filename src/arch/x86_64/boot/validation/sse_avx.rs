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

//! AVX and AVX-512 enabling through XCR0 when the CPU and CR4.OSXSAVE allow,
//! and `enable_sse_avx`, which runs every step then records the boot xstate
//! layout with `xstate::record_boot`.

use super::super::constants::{
    CR4_OSXSAVE, XCR0_AVX, XCR0_HI16_ZMM, XCR0_OPMASK, XCR0_SSE, XCR0_X87, XCR0_ZMM_HI256,
};
use super::super::cpu_ops::{read_cr4, read_xcr0, write_xcr0};
use super::super::error::BootError;
use super::sse_enable::enable_sse;
use crate::arch::x86_64::cpu;

/// # Safety
/// Ring 0, on the boot CPU, before any thread or interrupt handler uses
/// the FPU or vector registers.
pub unsafe fn enable_avx() -> Result<(), BootError> {
    let features = cpu::features();
    if !features.avx || !features.xsave {
        return Ok(());
    }
    let cr4 = read_cr4();
    if cr4 & CR4_OSXSAVE == 0 {
        return Ok(());
    }
    // SAFETY: ring 0 on the boot CPU (the contract of this function), with
    // OSXSAVE set and AVX and XSAVE reported, so x87, SSE and AVX are
    // components this CPU has.
    unsafe { write_xcr0(XCR0_X87 | XCR0_SSE | XCR0_AVX) };
    Ok(())
}

/// # Safety
/// Ring 0, on the boot CPU, before any thread or interrupt handler uses
/// the FPU or vector registers.
pub unsafe fn enable_avx512() -> Result<(), BootError> {
    let features = cpu::features();
    if !features.avx512f || !features.xsave {
        return Ok(());
    }
    let cr4 = read_cr4();
    if cr4 & CR4_OSXSAVE == 0 {
        return Ok(());
    }
    let current_xcr0 = read_xcr0();
    if current_xcr0 & XCR0_AVX == 0 {
        return Ok(());
    }
    // SAFETY: ring 0 on the boot CPU (the contract of this function), with
    // OSXSAVE set, AVX already on and AVX-512F reported, so the three
    // AVX-512 components are ones this CPU has.
    unsafe { write_xcr0(current_xcr0 | XCR0_OPMASK | XCR0_ZMM_HI256 | XCR0_HI16_ZMM) };
    Ok(())
}

/// # Safety
/// Ring 0, on the boot CPU, before any thread or interrupt handler uses
/// the FPU or vector registers.
pub unsafe fn enable_sse_avx() -> Result<(), BootError> {
    // SAFETY: the three steps share the contract of this function, and each
    // runs only after the one before it succeeded.
    unsafe {
        enable_sse()?;
        enable_avx()?;
        enable_avx512()?;
    }
    // SAFETY: boot CPU, after its components are enabled
    // and before any thread exists, which is `record_boot` contract.
    unsafe { crate::arch::x86_64::cpu::xstate::record_boot() };
    Ok(())
}
