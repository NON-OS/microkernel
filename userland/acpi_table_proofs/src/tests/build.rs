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

//! A table in memory: the 36-byte SDT header with its signature and the
//! length of what follows, then the body. The decoders read no checksum.

use alloc::vec::Vec;

pub(super) fn table(signature: &[u8; 4], body: &[u8]) -> Vec<u8> {
    let mut t = Vec::from(&signature[..]);
    t.extend_from_slice(&((36 + body.len()) as u32).to_le_bytes());
    t.resize(36, 0);
    t.extend_from_slice(body);
    t
}

pub(super) fn le16(v: u16) -> [u8; 2] {
    v.to_le_bytes()
}

pub(super) fn le32(v: u32) -> [u8; 4] {
    v.to_le_bytes()
}

pub(super) fn le64(v: u64) -> [u8; 8] {
    v.to_le_bytes()
}
