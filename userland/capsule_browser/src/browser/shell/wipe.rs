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

//! Setting to zero the bytes of what a clear takes, before they are let
//! go, so what a person cleared is not left in the browser's memory.

use alloc::string::String;
use core::sync::atomic::{compiler_fence, Ordering};

/// Sets every byte of `b` to zero.
pub fn bytes(b: &mut [u8]) {
    for byte in b.iter_mut() {
        // SAFETY: `byte` is a live, aligned and unique borrow of one byte.
        unsafe { core::ptr::write_volatile(byte, 0) };
    }
    compiler_fence(Ordering::SeqCst);
}

/// Sets every byte of `s` to zero; its length stays.
pub fn string(s: &mut String) {
    // SAFETY: a run of zero bytes is valid UTF-8, so `s` stays a String.
    bytes(unsafe { s.as_mut_vec() });
}
