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

//! `set_csr` and `clear_csr`: atomic `csrs`/`csrc` on `sstatus`, `sie` or
//! `sip`; any other CSR is `UnsupportedBitOp`.

use core::arch::asm;

use super::{CsrError, CsrResult};
use super::{SIE, SIP, SSTATUS};

/// `$op` (csrs or csrc) of `$bits` in the CSR named `$name`.
macro_rules! csr_bits {
    ($op:literal, $name:literal, $bits:expr) => {
        // SAFETY: an atomic set or clear of bits in SSTATUS, SIE or SIP,
        // which the kernel runs privileged enough to change. The state it
        // leaves (interrupts on or off, user access on or off, a pending
        // bit acknowledged) is the caller to answer for, per the fn
        // contract. No memory option is claimed, so memory stays ordered
        // around an interrupt or SUM change.
        unsafe { asm!(concat!($op, " ", $name, ", {}"), in(reg) $bits, options(nostack)) }
    };
}

/// Sets `bits` in SSTATUS, SIE or SIP.
///
/// # Safety
/// The caller is ready for the state the bits turn on: interrupts taken
/// from here on, or user memory reachable from supervisor mode.
pub unsafe fn set_csr(csr: usize, bits: usize) -> CsrResult<()> {
    match csr {
        SSTATUS => csr_bits!("csrs", "sstatus", bits),
        SIE => csr_bits!("csrs", "sie", bits),
        SIP => csr_bits!("csrs", "sip", bits),
        _ => return Err(CsrError::UnsupportedBitOp(csr)),
    }
    Ok(())
}

/// Clears `bits` in SSTATUS, SIE or SIP.
///
/// # Safety
/// The caller is ready for the state the bits turn off: an interrupt
/// source masked, or a pending interrupt dropped as handled.
pub unsafe fn clear_csr(csr: usize, bits: usize) -> CsrResult<()> {
    match csr {
        SSTATUS => csr_bits!("csrc", "sstatus", bits),
        SIE => csr_bits!("csrc", "sie", bits),
        SIP => csr_bits!("csrc", "sip", bits),
        _ => return Err(CsrError::UnsupportedBitOp(csr)),
    }
    Ok(())
}
