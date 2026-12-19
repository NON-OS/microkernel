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
//! MkConsentBand on the host: the answer a test sets and the rows it
//! writes into the buffer of the driver, and every ask kept per thread.

use std::cell::RefCell;

pub const CONSENT_BAND_AGAIN: u64 = 1;
pub const CONSENT_BAND_SHOW: i64 = 1;
pub const CONSENT_BAND_CLEAR: i64 = 2;

thread_local! {
    static NEXT: RefCell<Option<(i64, Vec<u32>)>> = const { RefCell::new(None) };
    static ASKED: RefCell<Vec<(u64, u64, u64)>> = const { RefCell::new(Vec::new()) };
}

/// The next ask answers `answer`, with `rows` written for it.
pub fn band_next(answer: i64, rows: Vec<u32>) {
    NEXT.with(|n| *n.borrow_mut() = Some((answer, rows)));
}

/// Every ask so far, as width, height and flags.
pub fn band_asks() -> Vec<(u64, u64, u64)> {
    ASKED.with(|a| a.borrow().clone())
}

pub fn mk_consent_band(width: u64, height: u64, flags: u64, out: *mut u8, out_len: u64) -> i64 {
    ASKED.with(|a| a.borrow_mut().push((width, height, flags)));
    let Some((answer, rows)) = NEXT.with(|n| n.borrow_mut().take()) else { return 0 };
    let bytes = rows.len() * 4;
    if bytes as u64 > out_len {
        return -22;
    }
    // SAFETY: `out` is the buffer the driver under test passed, `out_len`
    // bytes long, and `bytes` fits it (checked above).
    unsafe { core::ptr::copy_nonoverlapping(rows.as_ptr().cast::<u8>(), out, bytes) };
    answer
}
