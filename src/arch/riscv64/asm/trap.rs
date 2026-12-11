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

//! `trap_entry_addr`: the address of the assembly trap entry, for `stvec`.

extern "C" {
    static __riscv64_trap_entry: u8;
}

#[inline]
pub fn trap_entry_addr() -> usize {
    // SAFETY: the symbol is the trap entry the assembly defines in the
    // the text of the kernel; only its address is taken.
    unsafe { &__riscv64_trap_entry as *const u8 as usize }
}
