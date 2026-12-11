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

use core::arch::asm;

#[inline]
pub fn read_cr4() -> u64 {
    let value: u64;
    // SAFETY: a MOV from CR4 at ring 0 copies the register; it changes no state.
    unsafe {
        asm!("mov {}, cr4", out(reg) value, options(nomem, nostack, preserves_flags));
    }
    value
}

/// # Safety
/// Ring 0, and the value keeps PAE, SMEP, SMAP and every other bit the kernel relies on; a bit
/// this CPU lacks raises #GP.
#[inline]
pub unsafe fn write_cr4(value: u64) {
    // SAFETY: a MOV to CR4 at ring 0 with a value that keeps what the kernel relies on,
    // serialised by the LFENCE after it (the contract of this function).
    unsafe {
        asm!("mov cr4, {}", "lfence", in(reg) value, options(nomem, nostack, preserves_flags))
    };
}

#[inline]
pub fn read_cr8() -> u64 {
    let value: u64;
    // SAFETY: a MOV from CR8 at ring 0 copies the register; it changes no state.
    unsafe {
        asm!("mov {}, cr8", out(reg) value, options(nomem, nostack, preserves_flags));
    }
    value
}

/// # Safety
/// Ring 0; interrupts below the priority set stay masked until the caller restores it.
#[inline]
pub unsafe fn write_cr8(value: u64) {
    // SAFETY: a MOV to CR8 at ring 0; the masking it causes is for the caller (the contract of
    // this function).
    unsafe { asm!("mov cr8, {}", in(reg) value, options(nomem, nostack, preserves_flags)) };
}
