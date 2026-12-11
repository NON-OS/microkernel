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

//! The developer key that signed an app built on this machine, named as
//! the trust prompt of the desktop shell names it: BLAKE3-256 of the 32-byte
//! Ed25519 key, in lowercase hex, here split in groups of four.

use alloc::string::String;

use super::source::Source;

pub const LABEL: &str = "Developer key";

/// Hex digits in a group, and groups in the id.
const GROUP: usize = 4;
const GROUPS: usize = 16;

/// The 64 hex digits of the key id.
pub fn key_id(key: &[u8; 32]) -> [u8; 64] {
    hex(blake3::hash(key).as_bytes())
}

/// 32 bytes as 64 lowercase hex digits.
pub fn hex(bytes: &[u8; 32]) -> [u8; 64] {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = [0u8; 64];
    for (i, b) in bytes.iter().enumerate() {
        out[i * 2] = HEX[(b >> 4) as usize];
        out[i * 2 + 1] = HEX[(b & 0xF) as usize];
    }
    out
}

/// The id as the card says it, a space between groups of four, or None for
/// a listing not built on this machine.
pub fn shown(listing_id: &[u8], key: &[u8; 32]) -> Option<String> {
    (Source::of(listing_id) == Source::Community).then(|| grouped(&key_id(key)))
}

/// 64 hex digits, a space between groups of four.
pub fn grouped(digits: &[u8; 64]) -> String {
    let mut out = String::with_capacity(GROUPS * (GROUP + 1));
    for (i, group) in digits.chunks(GROUP).enumerate() {
        if i > 0 {
            out.push(' ');
        }
        out.extend(group.iter().map(|&c| char::from(c)));
    }
    out
}
