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

//! One line on the serial log from a fixed head and a reason. The kernel
//! takes each debug write as a line of its own, so a head, its reason and
//! the newline written apart came out as three lines. Kept free of the
//! kernel so the host proofs include it unchanged.

/// The longest line said: the head, the longest reason, the newline.
pub const LINE_MAX: usize = 160;

/// `head` then `why` then a newline, in `buf`, `why` cut to fit.
pub fn compose<'a>(buf: &'a mut [u8; LINE_MAX], head: &[u8], why: &[u8]) -> &'a [u8] {
    let head = &head[..head.len().min(LINE_MAX - 1)];
    let why = &why[..why.len().min(LINE_MAX - 1 - head.len())];
    let n = head.len() + why.len();
    buf[..head.len()].copy_from_slice(head);
    buf[head.len()..n].copy_from_slice(why);
    buf[n] = b'\n';
    &buf[..=n]
}
