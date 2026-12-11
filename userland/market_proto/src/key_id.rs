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

//! The id a developer key is shown by, the same on the Marketplace card and
//! in the trust prompt of the desktop shell: the BLAKE3-256 digest of the
//! 32-byte Ed25519 key, in lowercase hex, split in groups of four. Each side
//! hashes the key itself; this is the one spelling of the digest.

use alloc::string::String;

/// Hex digits in a group.
const GROUP: usize = 4;

/// The grouped id in bytes: 64 digits and the 15 spaces between groups.
pub const GROUPED_LEN: usize = 79;

/// The 64 lowercase hex digits of `digest`.
pub fn hex(digest: &[u8; 32]) -> [u8; 64] {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let digit = |n: u8| DIGITS.get(usize::from(n & 0xF)).copied().unwrap_or(b'0');
    let mut out = [0u8; 64];
    for (pair, b) in out.chunks_exact_mut(2).zip(digest) {
        pair.copy_from_slice(&[digit(b >> 4), digit(*b)]);
    }
    out
}

/// The digits of `digest`, a space between groups of four.
pub fn grouped(digest: &[u8; 32]) -> String {
    let mut out = String::with_capacity(GROUPED_LEN);
    for (i, group) in hex(digest).chunks(GROUP).enumerate() {
        if i > 0 {
            out.push(' ');
        }
        out.extend(group.iter().map(|&c| char::from(c)));
    }
    out
}
