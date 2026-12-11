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

//! `sbi_call`: one SBI `ecall` with extension and function ids and three
//! arguments, returning the error and value as `SbiRet`.

use core::arch::asm;

use super::ret::SbiRet;

/// One SBI call through ECALL.
///
/// # Safety
/// What the firmware does for `eid`/`fid` with these arguments keeps the
/// kernel state sound: no hart is started or resumed at an address that
/// is not a kernel entry, and no memory the kernel uses is changed.
pub unsafe fn sbi_call(eid: usize, fid: usize, a0: usize, a1: usize, a2: usize) -> SbiRet {
    let error: isize;
    let value: usize;
    // SAFETY: ECALL traps to the SBI firmware with the arguments in a0-a2,
    // a6 and a7 and returns in a0 and a1; its effect is the contract of this fn.
    unsafe {
        asm!(
            "ecall",
            inout("a0") a0 => error,
            inout("a1") a1 => value,
            in("a2") a2,
            in("a6") fid,
            in("a7") eid,
            options(nostack)
        );
    }
    SbiRet { error, value }
}
