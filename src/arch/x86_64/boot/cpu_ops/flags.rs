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

//! RFLAGS access through `pushfq`/`popfq`: `read_rflags` and the unsafe
//! `write_rflags`, whose caller vouches for the flag value.

use core::arch::asm;

#[inline]
pub fn read_rflags() -> u64 {
    let flags: u64;
    // SAFETY: pushfq/popfq are always valid
    unsafe {
        asm!(
            "pushfq",
            "pop {}",
            out(reg) flags,
            options(nomem, preserves_flags)
        );
    }
    flags
}

/// # Safety
/// The value keeps IF, AC, TF and the other system flags as the caller relies on them; a set TF
/// or a cleared IF changes how this CPU runs from here.
#[inline]
pub unsafe fn write_rflags(flags: u64) {
    // SAFETY: PUSH then POPFQ load flags the caller vouches for (the contract of this
    // function); the push and pop balance on the stack.
    unsafe {
        asm!(
            "push {}",
            "popfq",
            in(reg) flags,
            options(nomem)
        )
    };
}
