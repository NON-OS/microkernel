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

//! Erasing a range at the level set for the kernel: none, a single zero
//! pass, or one of the multi-pass erases.

use super::super::state::SANITIZATION_LEVEL;
use super::super::types::SanitizationLevel;
use super::super::zero::secure_zero;
use super::{dod_5220_erase, gutmann_erase, paranoid_erase};
use core::sync::atomic::Ordering;

/// # Safety
/// `[ptr, ptr + len)` is valid for writes and reads, and nothing else uses
/// it while it is erased.
pub unsafe fn sanitize(ptr: *mut u8, len: usize) {
    let level = SanitizationLevel::from_u64(SANITIZATION_LEVEL.load(Ordering::Relaxed));

    // SAFETY: each erase gets the range the contract of this function gives.
    unsafe {
        match level {
            SanitizationLevel::None => {}
            SanitizationLevel::Basic => secure_zero(ptr, len),
            SanitizationLevel::Standard => dod_5220_erase(ptr, len),
            SanitizationLevel::Paranoid => paranoid_erase(ptr, len),
            SanitizationLevel::Gutmann => gutmann_erase(ptr, len),
        }
    }
}

pub fn sanitize_slice(slice: &mut [u8]) {
    // SAFETY: a slice this call borrows mutably: valid and unshared.
    unsafe { sanitize(slice.as_mut_ptr(), slice.len()) };
}
