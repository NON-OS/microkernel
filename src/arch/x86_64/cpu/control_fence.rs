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

//! Memory fences `lfence`, `mfence` and `sfence`, which also stop compiler
//! reordering, and `serialize`, which issues CPUID leaf 0.

use super::cpuid::cpuid;
use core::arch::asm;

#[inline]
pub fn lfence() {
    // SAFETY: LFENCE only orders loads and instruction issue; it writes no memory. Not `nomem`: the
    // compiler must not move its own accesses across the fence either.
    unsafe {
        asm!("lfence", options(nostack));
    }
}

#[inline]
pub fn mfence() {
    // SAFETY: MFENCE only orders loads and stores; it writes no memory. Not `nomem`: the
    // compiler must not move its own accesses across the fence either.
    unsafe {
        asm!("mfence", options(nostack));
    }
}

#[inline]
pub fn sfence() {
    // SAFETY: SFENCE only orders stores; it writes no memory. Not `nomem`: the
    // compiler must not move its own accesses across the fence either.
    unsafe {
        asm!("sfence", options(nostack));
    }
}

#[inline]
pub fn serialize() {
    let _: (u32, u32, u32, u32) = cpuid(0);
}
