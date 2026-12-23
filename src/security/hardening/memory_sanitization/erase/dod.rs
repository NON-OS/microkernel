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

//! The DoD 5220.22-M style erase: zeros, ones, a random pattern and zeros
//! again, then a read back that reports any byte left set.

use super::super::primitives::{memory_fence, volatile_read_u8, volatile_write_u8};
use super::super::state::{BYTES_SANITIZED, SANITIZATION_CALLS};
use core::sync::atomic::Ordering;

/// # Safety
/// `[ptr, ptr + len)` is valid for writes and reads, and nothing else uses
/// it while it is erased.
#[inline(never)]
pub unsafe fn dod_5220_erase(ptr: *mut u8, len: usize) {
    // SAFETY: the same range under the same contract.
    let set = unsafe { erase_seeded(ptr, len, crate::crypto::rng::random_u64()) };
    if set != 0 {
        crate::log::error!("[SANITIZE] Memory verification failed: {} bytes set", set);
    }
}

/// The passes of `dod_5220_erase` from a seed the caller has, with no lock
/// taken and nothing logged; how many bytes read back set.
///
/// # Safety
/// As for `dod_5220_erase`.
#[inline(never)]
pub(in super::super) unsafe fn erase_seeded(ptr: *mut u8, len: usize, seed: u64) -> usize {
    for i in 0..len {
        // SAFETY: i < len, inside the range the contract of this function
        // makes writable.
        unsafe { volatile_write_u8(ptr.add(i), 0x00) };
    }
    memory_fence();

    for i in 0..len {
        // SAFETY: i < len, inside the range the contract of this function
        // makes writable.
        unsafe { volatile_write_u8(ptr.add(i), 0xFF) };
    }
    memory_fence();

    // A xorshift state of zero would stay zero.
    let mut rng_state = seed | 1;
    for i in 0..len {
        rng_state ^= rng_state << 13;
        rng_state ^= rng_state >> 7;
        rng_state ^= rng_state << 17;
        // SAFETY: i < len, inside the range the contract of this function
        // makes writable.
        unsafe { volatile_write_u8(ptr.add(i), rng_state as u8) };
    }
    memory_fence();

    for i in 0..len {
        // SAFETY: i < len, inside the range the contract of this function
        // makes writable.
        unsafe { volatile_write_u8(ptr.add(i), 0x00) };
    }
    memory_fence();

    // SAFETY: i < len, inside the range the contract of this function makes
    // readable.
    let set = (0..len).filter(|&i| unsafe { volatile_read_u8(ptr.add(i)) } != 0).count();

    BYTES_SANITIZED.fetch_add(len * 4, Ordering::Relaxed);
    SANITIZATION_CALLS.fetch_add(1, Ordering::Relaxed);
    set
}
