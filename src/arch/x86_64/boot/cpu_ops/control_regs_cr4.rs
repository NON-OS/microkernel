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

#[inline]
pub unsafe fn write_cr4(value: u64) {
    // Serialise so subsequent instructions observe the new CR4 (PAE,
    // SMEP, SMAP, OSFXSR, OSXMMEXCPT, etc.).
    asm!("mov cr4, {}", "lfence", in(reg) value, options(nomem, nostack, preserves_flags));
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

#[inline]
pub unsafe fn write_cr8(value: u64) {
    asm!("mov cr8, {}", in(reg) value, options(nomem, nostack, preserves_flags));
}
