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

//! Clears the allocation tags and the data of a byte range, one 16-byte
//! granule at a time, with STZG.

use core::arch::asm;

/// Zeroes the tags and the data of every 16-byte granule `[ptr, ptr + size)`
/// touches.
///
/// # Safety
/// Those granules, rounded out to 16 bytes, are tagged memory the caller
/// owns and holds no reference into: STZG zeroes their data too.
pub unsafe fn clear_tag(ptr: *mut u8, size: usize) {
    let aligned_ptr = (ptr as u64) & !0xF;
    let granules = size.saturating_add(15) / 16;
    for i in 0..granules {
        // SAFETY: a granule inside the range the caller of this fn owns.
        unsafe { clear_granule(aligned_ptr + (i as u64 * 16)) };
    }
}

/// # Safety
/// As clear_tag, for the one granule at `addr`.
unsafe fn clear_granule(addr: u64) {
    /*
     * STZG takes the tag from bits [59:56] of a general register, and register
     * 31 in that field is SP, not XZR, so the zero tag has to come from a
     * register that holds 0.
     */
    // SAFETY: STZG zeroes the tag and the 16 data bytes of the granule at
    // `addr`, which the caller of this fn owns.
    unsafe {
        asm!("stzg {tag}, [{addr}]", tag = in(reg) 0u64, addr = in(reg) addr, options(nostack, preserves_flags));
    }
}
