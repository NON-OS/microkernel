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

//! CR4 access for the SMM module: `read_cr4` and the unsafe `write_cr4`,
//! whose caller keeps every CR4 bit the kernel relies on.

#[inline]
pub unsafe fn read_cr4() -> u64 {
    let cr4: u64;
    // SAFETY: a MOV from CR4 at ring 0 copies the register; it changes no state.
    unsafe {
        core::arch::asm!("mov {}, cr4", out(reg) cr4);
    }
    cr4
}

/// # Safety
/// Ring 0, and `value` keeps every CR4 bit the kernel relies on (PAE,
/// PGE, OSFXSR and the rest) as it is.
#[inline]
pub unsafe fn write_cr4(value: u64) {
    // SAFETY: the contract of this fn; no `nomem`, as some bits change how
    // memory is reached.
    unsafe {
        core::arch::asm!("mov cr4, {}", in(reg) value);
    }
}
