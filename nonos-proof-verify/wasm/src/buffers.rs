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

//! Allocate and read buffers passed across the browser interface.

fn layout(len: usize) -> Option<std::alloc::Layout> {
    std::alloc::Layout::from_size_align(len, 8).ok()
}

/// A buffer of `len` bytes, or null when `len` is 0 or too large.
#[no_mangle]
pub extern "C" fn npv_alloc(len: usize) -> *mut u8 {
    match layout(len) {
        // SAFETY: a nonzero size and a valid layout.
        Some(l) if len != 0 => unsafe { std::alloc::alloc(l) },
        _ => core::ptr::null_mut(),
    }
}

/// # Safety
/// `ptr` came from `npv_alloc(len)` with this `len` and is not used after.
#[no_mangle]
pub unsafe extern "C" fn npv_free(ptr: *mut u8, len: usize) {
    if let (false, Some(l)) = (ptr.is_null() || len == 0, layout(len)) {
        // SAFETY: the caller supplies the original allocation and its length.
        unsafe { std::alloc::dealloc(ptr, l) }
    }
}

/// # Safety
/// `ptr` is null with `len` 0, or points to `len` readable bytes.
pub(super) unsafe fn bytes<'a>(ptr: *const u8, len: usize) -> Option<&'a [u8]> {
    match (ptr.is_null(), len) {
        (_, 0) => Some(&[]),
        (true, _) => None,
        // SAFETY: non-null, and the caller contract gives `len` bytes.
        (false, _) => Some(unsafe { core::slice::from_raw_parts(ptr, len) }),
    }
}
