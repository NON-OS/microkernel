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

//! `enable_sse`: requires SSE, SSE2 and FXSR, clears CR0.EM, sets CR0.MP,
//! and sets CR4.OSFXSR, OSXMMEXCPT and, with XSAVE, OSXSAVE.

use super::super::constants::{CR4_OSFXSR, CR4_OSXMMEXCPT, CR4_OSXSAVE};
use super::super::cpu_ops::{read_cr0, read_cr4, write_cr0, write_cr4};
use super::super::error::BootError;
use crate::arch::x86_64::cpu;

/// # Safety
/// Ring 0, on the boot CPU, before any thread or interrupt handler uses
/// the FPU or vector registers.
pub unsafe fn enable_sse() -> Result<(), BootError> {
    let features = cpu::features();
    if !features.sse {
        return Err(BootError::NoSse);
    }
    if !features.sse2 {
        return Err(BootError::NoSse2);
    }
    if !features.fxsr {
        return Err(BootError::NoFxsr);
    }

    let mut cr0 = read_cr0();
    cr0 &= !(1 << 2);
    cr0 |= 1 << 1;
    // SAFETY: ring 0 on the boot CPU (the contract of this function); only
    // EM is cleared and MP set, so paging and protection are kept.
    unsafe { write_cr0(cr0) };

    let mut cr4 = read_cr4();
    cr4 |= CR4_OSFXSR | CR4_OSXMMEXCPT;
    if features.xsave {
        cr4 |= CR4_OSXSAVE;
    }
    // SAFETY: ring 0 on the boot CPU; only OSFXSR, OSXMMEXCPT and, where
    // XSAVE is reported, OSXSAVE are added to what CR4 held.
    unsafe { write_cr4(cr4) };

    Ok(())
}
