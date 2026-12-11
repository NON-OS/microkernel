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

//! Speculation barriers: `lfence`, `mfence` and `sfence` wrappers.

#[inline(always)]
pub fn lfence() {
    // SAFETY: LFENCE is always safe to execute.
    unsafe {
        core::arch::asm!("lfence", options(nomem, nostack, preserves_flags));
    }
}

#[inline(always)]
pub fn mfence() {
    // SAFETY: MFENCE is always safe to execute.
    unsafe {
        core::arch::asm!("mfence", options(nomem, nostack, preserves_flags));
    }
}

#[inline(always)]
pub fn sfence() {
    // SAFETY: SFENCE is always safe to execute.
    unsafe {
        core::arch::asm!("sfence", options(nomem, nostack, preserves_flags));
    }
}
