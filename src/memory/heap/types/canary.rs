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

//! Volatile access to the redzone immediately after the requested bytes.

/// Store the canary without requiring alignment past the allocation body.
///
/// # Safety
/// `at` must point to eight writable bytes of a live allocation.
pub(crate) unsafe fn write(at: *mut u8, value: u64) {
    // SAFETY: the caller supplies the byte range. The array has byte alignment.
    unsafe { at.cast::<[u8; 8]>().write_volatile(value.to_ne_bytes()) };
}

/// Read the canary without requiring alignment past the allocation body.
///
/// # Safety
/// `at` must point to eight initialized bytes of a live allocation.
pub(crate) unsafe fn read(at: *const u8) -> u64 {
    // SAFETY: the caller supplies the byte range. The array has byte alignment.
    u64::from_ne_bytes(unsafe { at.cast::<[u8; 8]>().read_volatile() })
}
