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

//! The raw ends of the DOM callbacks: the page's tree behind the engine's
//! opaque pointer, a C string read in, and a string copied out for C to free.

use alloc::string::String;
use core::ffi::c_void;
use core::ptr;
use core::slice;

use crate::browser::dom::Dom;

extern "C" {
    fn malloc(n: usize) -> *mut u8;
}

/// The page's tree that the engine's context carries.
///
/// # Safety
///
/// `host` is the pointer to the page's `Dom` the engine was handed, and no
/// other reference to that tree lives while the callback runs: script runs
/// synchronously, so the DOM is not touched elsewhere meanwhile.
pub(crate) unsafe fn dom<'a>(host: *mut c_void) -> &'a mut Dom {
    &mut *(host as *mut Dom)
}

/// A C string as text, bytes that are not UTF-8 replaced; empty for null.
///
/// # Safety
///
/// `p` is null or points at readable bytes that end in a NUL.
pub(crate) unsafe fn cstr(p: *const u8) -> String {
    if p.is_null() {
        return String::new();
    }
    let mut n = 0;
    while *p.add(n) != 0 {
        n += 1;
    }
    String::from_utf8_lossy(slice::from_raw_parts(p, n)).into_owned()
}

/// `s` copied into the engine's allocator with a NUL after it, for the C
/// side to own and free; null when the allocation fails.
///
/// # Safety
///
/// The result is handed to the C side, which owns it and frees it.
pub(crate) unsafe fn cdup(s: &str) -> *mut u8 {
    let b = s.as_bytes();
    let p = malloc(b.len() + 1);
    if p.is_null() {
        return p;
    }
    ptr::copy_nonoverlapping(b.as_ptr(), p, b.len());
    *p.add(b.len()) = 0;
    p
}
