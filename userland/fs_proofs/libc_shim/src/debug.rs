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

//! The kernel log. Each test thread keeps the lines said on it, so a proof
//! can ask what a handler printed (take_debug_lines).

use std::cell::RefCell;

thread_local! {
    static LINES: RefCell<Vec<Vec<u8>>> = const { RefCell::new(Vec::new()) };
}

pub fn mk_debug(buf: *const u8, len: usize) -> i64 {
    if buf.is_null() {
        return -14;
    }
    // SAFETY: debug_line hands the pointer and length of a live slice.
    let line = unsafe { std::slice::from_raw_parts(buf, len) };
    LINES.with(|l| l.borrow_mut().push(line.to_vec()));
    len as i64
}

/// The lines said on this test thread since the last take, oldest first.
pub fn take_debug_lines() -> Vec<Vec<u8>> {
    LINES.with(|l| core::mem::take(&mut *l.borrow_mut()))
}
