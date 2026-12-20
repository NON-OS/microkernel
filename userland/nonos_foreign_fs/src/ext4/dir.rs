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

//! Directory entries, block by block. An htree index block looks to this
//! reader like one empty entry spanning the block, and the checksum tail
//! like a short empty one, so both are passed over as Linux readers without
//! the index pass over them. A record that does not fit its block fails the
//! directory: past it, nothing in the block can be placed.

use alloc::string::String;
use alloc::vec::Vec;

use crate::le::{u16_at, u32_at};
use crate::FsError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// The name as UTF-8; bytes that are not read as U+FFFD.
    pub name: String,
    pub dir: bool,
    pub ino: u32,
    pub size: u64,
}

/// The (name, inode) pairs of a directory read whole, `.` and `..` left out.
pub(super) fn names(
    bytes: &[u8],
    block: usize,
    seed: Option<u32>,
) -> Result<Vec<(String, u32)>, FsError> {
    let mut out = Vec::new();
    for b in bytes.chunks(block) {
        let mut at = 0;
        while at + 8 <= b.len() {
            let ino = u32_at(b, at);
            let rec = u16_at(b, at + 4) as usize;
            let len = b[at + 6] as usize;
            if rec < 8 || !rec.is_multiple_of(4) || at + rec > b.len() || 8 + len > rec {
                return Err(FsError::Corrupt("directory record"));
            }
            let name = &b[at + 8..at + 8 + len];
            if ino != 0 && len > 0 && name != b"." && name != b".." {
                out.push((String::from_utf8_lossy(name).into_owned(), ino));
            }
            at += rec;
        }
        // A leaf block ends in a checksum tail; an htree index block does
        // not, and is passed over as a reader without the index does.
        let tail = b.len() >= 12 && b[b.len() - 12..b.len() - 4] == [0, 0, 0, 0, 12, 0, 0, 0xDE];
        if let (Some(s), true) = (seed, tail) {
            super::csum::tail(s, b, b.len() - 12, b.len() - 4, "ext4 directory checksum")?;
        }
    }
    Ok(out)
}
