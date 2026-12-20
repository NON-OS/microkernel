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

//! The checksum tail a directory leaf block ends in when the volume keeps
//! checksums: twelve bytes shaped as an empty record, the last four the
//! CRC32C of the records before it under the seed of the directory inode.

use super::super::csum::crc32c;
use super::dirent::TAIL;

/// Seals a leaf block: its tail holds the checksum of the records before it.
pub(super) fn seal(b: &mut [u8], iseed: u32) {
    let end = b.len() - TAIL;
    let sum = crc32c(iseed, &b[..end]);
    b[end + 8..end + 12].copy_from_slice(&sum.to_le_bytes());
}

/// Whether a block ends in a checksum tail.
pub(super) fn has_tail(b: &[u8]) -> bool {
    b.len() >= TAIL && b[b.len() - TAIL..b.len() - 4] == [0, 0, 0, 0, 12, 0, 0, 0xDE]
}
