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

//! The `struct linux_dirent` of the old getdents: d_ino, d_off, d_reclen,
//! the name and its terminator, then the type in the last byte of the
//! record, as Linux lays it out. A libc walks by adding d_reclen.

use alloc::vec::Vec;

/// d_ino, d_off, d_reclen: 8 + 8 + 2.
pub const HEADER_OLD: usize = 18;

/// The bytes one entry occupies: the name, its terminator and the type
/// byte, rounded up to eight.
pub fn record_len_old(name: &[u8]) -> usize {
    (HEADER_OLD + name.len() + 2).div_ceil(8) * 8
}

pub fn encode_old(out: &mut Vec<u8>, name: &[u8], index: u64, kind: u8) {
    let len = record_len_old(name);
    let start = out.len();
    out.extend_from_slice(&(index + 1).to_le_bytes());
    out.extend_from_slice(&(index as i64 + 1).to_le_bytes());
    out.extend_from_slice(&(len as u16).to_le_bytes());
    out.extend_from_slice(name);
    out.resize(start + len - 1, 0);
    out.push(kind);
}
