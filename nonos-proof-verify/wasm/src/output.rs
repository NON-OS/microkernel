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

//! Copy the report and diagnostic output into caller buffers.

use super::state;

fn copy_out(s: &str, buf: *mut u8, len: usize) -> usize {
    if !buf.is_null() {
        let n = s.len().min(len);
        // SAFETY: the caller contract gives `len` writable bytes at `buf`.
        unsafe { core::ptr::copy_nonoverlapping(s.as_ptr(), buf, n) };
    }
    s.len()
}

/// # Safety
/// `buf` is null or points to `len` writable bytes. Copies at most `len`
/// bytes of the latest report and returns its full length.
#[no_mangle]
pub unsafe extern "C" fn npv_stdout(buf: *mut u8, len: usize) -> usize {
    copy_out(&state().stdout, buf, len)
}

/// # Safety
/// As `npv_stdout`, for what the last run wrote to standard error.
#[no_mangle]
pub unsafe extern "C" fn npv_stderr(buf: *mut u8, len: usize) -> usize {
    copy_out(&state().stderr, buf, len)
}
