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

//! `lfence`, `mfence` and `sfence`, declared without `nomem` so they also
//! act as compiler barriers, and `invlpg` to drop one TLB translation.

use core::arch::asm;

/*
 * The three fences order the memory of the CPU accesses and so must also stop
 * the compiler moving its own across them: none claims `nomem`.
 */

#[inline]
pub fn lfence() {
    // SAFETY: LFENCE only orders loads and instruction issue; it reads and
    // writes no memory and no allocated register.
    unsafe { asm!("lfence", options(nostack, preserves_flags)) }
}

#[inline]
pub fn mfence() {
    // SAFETY: MFENCE only orders loads and stores; it reads and writes no
    // memory and no allocated register.
    unsafe { asm!("mfence", options(nostack, preserves_flags)) }
}

#[inline]
pub fn sfence() {
    // SAFETY: SFENCE only orders stores; it reads and writes no memory and
    // no allocated register.
    unsafe { asm!("sfence", options(nostack, preserves_flags)) }
}

#[inline]
pub fn invlpg(addr: u64) {
    // SAFETY: INVLPG at ring 0 drops any cached translation for `addr`,
    // and the CPU walks the page tables again; any address is a legal
    // operand and a dropped entry only costs a walk.
    unsafe { asm!("invlpg [{}]", in(reg) addr, options(nostack, preserves_flags)) }
}
