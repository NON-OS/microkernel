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

//! The lines this capsule prints, built without an allocator.

use nonos_libc::slice::bytes::debug_line;

const MAX: usize = 256;

/// `head`, the decimal `value`, then `tail`, as one line.
pub fn marker(head: &[u8], value: u64, tail: &[u8]) {
    let mut buf = [0u8; MAX];
    let mut len = 0;
    let mut push = |bytes: &[u8]| {
        let n = bytes.len().min(MAX - len);
        buf[len..len + n].copy_from_slice(&bytes[..n]);
        len += n;
    };
    push(head);
    let mut digits = [0u8; 20];
    let (mut i, mut v) = (digits.len(), value);
    while i == digits.len() || v != 0 {
        i -= 1;
        digits[i] = b'0' + (v % 10) as u8;
        v /= 10;
    }
    push(&digits[i..]);
    push(tail);
    let _ = debug_line(&buf[..len]);
}

pub fn note(text: &[u8]) {
    let _ = debug_line(text);
}
