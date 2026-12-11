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

//! The paranoid erase: seven fixed patterns, each fenced, then zeros.

use super::super::primitives::{memory_fence, volatile_write_u8};
use super::super::state::{BYTES_SANITIZED, SANITIZATION_CALLS};
use core::sync::atomic::Ordering;

/// # Safety
/// `[ptr, ptr + len)` is valid for writes and reads, and nothing else uses
/// it while it is erased.
#[inline(never)]
pub unsafe fn paranoid_erase(ptr: *mut u8, len: usize) {
    const PATTERNS: [u8; 7] = [0x00, 0xFF, 0x55, 0xAA, 0x92, 0x49, 0x24];

    for pattern in PATTERNS {
        for i in 0..len {
            // SAFETY: i < len, inside the range the contract of this function
            // makes writable.
            unsafe { volatile_write_u8(ptr.add(i), pattern) };
        }
        memory_fence();
    }

    for i in 0..len {
        // SAFETY: i < len, inside the range the contract of this function
        // makes writable.
        unsafe { volatile_write_u8(ptr.add(i), 0x00) };
    }
    memory_fence();

    BYTES_SANITIZED.fetch_add(len * 8, Ordering::Relaxed);
    SANITIZATION_CALLS.fetch_add(1, Ordering::Relaxed);
}
