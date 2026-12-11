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

//! `write_csr`: `csrw` of a supervisor CSR such as `stvec`, `satp` or
//! `sstatus`; the caller vouches for the value.

use core::arch::asm;

use super::{CsrError, CsrResult};
use super::{SATP, SCAUSE, SCOUNTEREN, SEPC, SIE, SIP, SSCRATCH, SSTATUS, STVAL, STVEC};

/// CSRW of `$v` to the CSR named `$name`.
macro_rules! csrw {
    ($name:literal, $v:expr) => {
        // SAFETY: a write to a supervisor CSR, which the kernel runs
        // privileged enough to make. What the new value means (a trap
        // vector, a page table root, an interrupt enable) is this fn
        // caller to answer for, per the contract of write_csr. No memory
        // option is claimed, so the compiler keeps memory ordered around a
        // SATP or STVEC change.
        unsafe { asm!(concat!("csrw ", $name, ", {}"), in(reg) $v, options(nostack)) }
    };
}

/// Writes `value` to the supervisor CSR `csr`.
///
/// # Safety
/// The value must be one the kernel can run with: STVEC the address of a
/// trap entry, SATP a page table root mapping the running kernel, SSTATUS
/// and SIE an interrupt and access state the caller is ready for, SEPC and
/// SSCRATCH what the next trap return or entry expects.
pub unsafe fn write_csr(csr: usize, value: usize) -> CsrResult<()> {
    match csr {
        SSTATUS => csrw!("sstatus", value),
        SIE => csrw!("sie", value),
        STVEC => csrw!("stvec", value),
        SCOUNTEREN => csrw!("scounteren", value),
        SSCRATCH => csrw!("sscratch", value),
        SEPC => csrw!("sepc", value),
        SCAUSE => csrw!("scause", value),
        STVAL => csrw!("stval", value),
        SIP => csrw!("sip", value),
        SATP => csrw!("satp", value),
        _ => return Err(CsrError::UnsupportedWrite(csr)),
    }
    Ok(())
}
