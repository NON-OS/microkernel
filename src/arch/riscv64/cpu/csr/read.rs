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

//! `read_csr` and named readers (`sstatus`, `scause`, `sepc`, `stval`,
//! `time`, `cycle`): `csrr` of the supervisor CSRs and user counters.

use core::arch::asm;

use super::{CsrError, CsrResult};
use super::{
    CYCLE, INSTRET, SATP, SCAUSE, SCOUNTEREN, SEPC, SIE, SIP, SSCRATCH, SSTATUS, STVAL, STVEC, TIME,
};

/// CSRR of the CSR named `$name`.
macro_rules! csrr {
    ($name:literal) => {{
        let v: usize;
        // SAFETY: a read of a supervisor CSR or a user counter, which the
        // kernel runs privileged enough to read; it changes no state and
        // writes only the output register. A counter the M-mode firmware
        // hides raises an illegal-instruction trap, which is defined.
        unsafe { asm!(concat!("csrr {}, ", $name), out(reg) v, options(nostack)) };
        v
    }};
}

pub fn read_csr(csr: usize) -> CsrResult<usize> {
    Ok(match csr {
        SSTATUS => csrr!("sstatus"),
        SIE => csrr!("sie"),
        STVEC => csrr!("stvec"),
        SCOUNTEREN => csrr!("scounteren"),
        SSCRATCH => csrr!("sscratch"),
        SEPC => csrr!("sepc"),
        SCAUSE => csrr!("scause"),
        STVAL => csrr!("stval"),
        SIP => csrr!("sip"),
        SATP => csrr!("satp"),
        CYCLE => csrr!("cycle"),
        TIME => csrr!("time"),
        INSTRET => csrr!("instret"),
        _ => return Err(CsrError::UnsupportedRead(csr)),
    })
}

pub fn read_sstatus() -> CsrResult<usize> {
    read_csr(SSTATUS)
}
pub fn read_sepc() -> CsrResult<usize> {
    read_csr(SEPC)
}
pub fn read_scause() -> CsrResult<usize> {
    read_csr(SCAUSE)
}
pub fn read_stval() -> CsrResult<usize> {
    read_csr(STVAL)
}
pub fn read_time() -> CsrResult<u64> {
    read_csr(TIME).map(|v| v as u64)
}
pub fn read_cycle() -> CsrResult<u64> {
    read_csr(CYCLE).map(|v| v as u64)
}
