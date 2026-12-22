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

//! SBI hart state management: start, stop, suspend and status of a hart.

use crate::arch::riscv64::sbi::base::sbi_call;
use crate::arch::riscv64::sbi::SbiError;

use super::constants::*;
use super::status::HartStatus;

/// # Safety
/// As sbi_call, for the HSM function `fid`.
unsafe fn unit(fid: usize, a0: usize, a1: usize, a2: usize) -> Result<(), SbiError> {
    // SAFETY: the contract of this fn, passed on.
    let ret = unsafe { sbi_call(EID_HSM, fid, a0, a1, a2) };
    if ret.error != 0 {
        Err(SbiError::from(ret.error))
    } else {
        Ok(())
    }
}

/// # Safety
/// `start_addr` is a kernel entry that expects to run with `opaque` in a1
/// (and the hart id in a0) on a stopped hart.
pub unsafe fn hart_start(hartid: u64, start_addr: u64, opaque: u64) -> Result<(), SbiError> {
    // SAFETY: the contract of this fn, passed on.
    unsafe { unit(FID_HART_START, hartid as usize, start_addr as usize, opaque as usize) }
}

pub fn hart_stop() -> Result<(), SbiError> {
    // SAFETY: HART_STOP only stops the calling hart; no address is passed.
    unsafe { unit(FID_HART_STOP, 0, 0, 0) }
}

pub fn hart_get_status(hartid: u64) -> Result<HartStatus, SbiError> {
    // SAFETY: HART_GET_STATUS only reports the state of a hart.
    let ret = unsafe { sbi_call(EID_HSM, FID_HART_GET_STATUS, hartid as usize, 0, 0) };
    if ret.error != 0 {
        Err(SbiError::from(ret.error))
    } else {
        Ok(HartStatus::from(ret.value))
    }
}

/// # Safety
/// For a non-retentive suspend, `resume_addr` is a kernel entry that
/// expects `opaque` in a1, as for hart_start.
pub unsafe fn hart_suspend(
    suspend_type: u32,
    resume_addr: u64,
    opaque: u64,
) -> Result<(), SbiError> {
    // SAFETY: the contract of this fn, passed on.
    unsafe { unit(FID_HART_SUSPEND, suspend_type as usize, resume_addr as usize, opaque as usize) }
}
