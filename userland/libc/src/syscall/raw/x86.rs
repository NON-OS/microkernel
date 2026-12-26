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
use super::x86_asm::raw_syscall_asm;

/// The trap this build makes a call with: the NONOS kernel's own.
pub const TRAP: &str = "x86_64-nonos";

#[inline]
pub(in crate::syscall) unsafe fn raw(
    num: i64,
    a1: u64,
    a2: u64,
    a3: u64,
    a4: u64,
    a5: u64,
    a6: u64,
) -> i64 {
    // SAFETY: `raw` contract is passed on whole: a syscall number and
    // arguments whose pointers name memory the caller holds for the call.
    unsafe { raw_syscall_asm(num, a1, a2, a3, a4, a5, a6) }
}
