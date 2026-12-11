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

//! Inline assembly accessors for CR0, CR2 and CR3: `read_cr0`, `read_cr2`,
//! `read_cr3` and the unsafe `write_cr0` and `write_cr3`.

use core::arch::asm;

#[inline]
pub fn read_cr0() -> u64 {
    let value: u64;
    // SAFETY: a MOV from CR0 at ring 0 copies the register; it changes no state.
    unsafe {
        asm!("mov {}, cr0", out(reg) value, options(nomem, nostack, preserves_flags));
    }
    value
}

/// # Safety
/// Ring 0, and the value keeps paging, protection and write protection as the kernel relies on
/// them.
#[inline]
pub unsafe fn write_cr0(value: u64) {
    // SAFETY: a MOV to CR0 at ring 0 with a value that keeps paging and protection (the
    // contract of this function).
    unsafe { asm!("mov cr0, {}", in(reg) value, options(nomem, nostack, preserves_flags)) };
}

#[inline]
pub fn read_cr2() -> u64 {
    let value: u64;
    // SAFETY: a MOV from CR2 at ring 0 copies the register; it changes no state.
    unsafe {
        asm!("mov {}, cr2", out(reg) value, options(nomem, nostack, preserves_flags));
    }
    value
}

#[inline]
pub fn read_cr3() -> u64 {
    let value: u64;
    // SAFETY: a MOV from CR3 at ring 0 copies the register; it changes no state.
    unsafe {
        asm!("mov {}, cr3", out(reg) value, options(nomem, nostack, preserves_flags));
    }
    value
}

/// # Safety
/// Ring 0, and `value` names a PML4 that maps the running kernel, its stack and the directmap.
#[inline]
pub unsafe fn write_cr3(value: u64) {
    // SAFETY: a MOV to CR3 at ring 0 naming tables that map the running kernel (the contract of
    // this function).
    unsafe { asm!("mov cr3, {}", in(reg) value, options(nomem, nostack, preserves_flags)) };
}
