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

//! Zeroing a range once: `secure_zero` for memory a caller holds by raw
//! pointer, `secure_zero_slice` for a slice it borrows.

#[cfg(not(target_arch = "x86_64"))]
use super::primitives::volatile_write_u8;

/// Writes 0 over `[ptr, ptr + len)`. On x86_64 the store loop is the
/// assembly routine in scrub.S, so the wipe never depends on what a
/// compiler decides a volatile loop means: rep stosb writes the range,
/// sfence orders it, and the audit surface is four instructions. Other
/// architectures keep the volatile byte walk until they grow their own.
///
/// # Safety
/// `[ptr, ptr + len)` is valid for writes and nothing else uses it while
/// it is zeroed.
#[inline(never)]
pub unsafe fn secure_zero(ptr: *mut u8, len: usize) {
    #[cfg(target_arch = "x86_64")]
    // SAFETY: the range is writable and unshared (the contract of this
    // function); the routine writes exactly that range.
    unsafe {
        super::scrub_asm::nonos_scrub_bytes(ptr, len)
    };

    #[cfg(not(target_arch = "x86_64"))]
    for i in 0..len {
        // SAFETY: i < len, inside the range the contract of this function
        // makes writable.
        unsafe { volatile_write_u8(ptr.add(i), 0) };
    }
}

#[inline(always)]
pub fn secure_zero_slice(slice: &mut [u8]) {
    // SAFETY: a slice this call borrows mutably: valid and unshared.
    unsafe { secure_zero(slice.as_mut_ptr(), slice.len()) };
}
