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

//! The EL1 exception vector table from `vectors.S`, and its address, which
//! VBAR_EL1 is checked against.

extern "C" {
    static __aarch64_vectors_el1: u8;
}

#[inline]
pub fn vectors_el1_addr() -> u64 {
    // SAFETY: the symbol is the vector table vectors.S defines in the
    // the text of the kernel, so its address is fixed and readable; only the address
    // is taken.
    unsafe { &__aarch64_vectors_el1 as *const u8 as u64 }
}
