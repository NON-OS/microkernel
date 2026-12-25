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

//! Directory blocks as the writer changes them: a name added in the slack
//! of a record, a name taken out by giving its room to the record before
//! it, a fresh empty block, and the first block of a new directory.

use alloc::vec;
use alloc::vec::Vec;

use crate::le::{u16_at, u32_at};
use crate::FsError;

pub(super) const FT_FILE: u8 = 1;
pub(super) const FT_DIR: u8 = 2;
pub(super) const TAIL: usize = 12;

fn need(name_len: usize) -> usize {
    (8 + name_len).div_ceil(4) * 4
}

fn record(b: &mut [u8], at: usize, ino: u32, rec: usize, name: &[u8], ft: u8) {
    b[at..at + 4].copy_from_slice(&ino.to_le_bytes());
    b[at + 4..at + 6].copy_from_slice(&(rec as u16).to_le_bytes());
    b[at + 6] = name.len() as u8;
    b[at + 7] = ft;
    b[at + 8..at + 8 + name.len()].copy_from_slice(name);
}

/// The bytes of a block that hold records: all of it, or all but its tail.
fn body(b: &[u8], sealed: bool) -> usize {
    if sealed {
        b.len() - TAIL
    } else {
        b.len()
    }
}

/// A record whose name does not fit inside it: the block is damaged, and
/// nothing in it is changed.
const DAMAGED: FsError = FsError::Corrupt("a directory record");

/// Adds `name` for `ino` where a record has room past its own name. False
/// when the block has none.
pub(super) fn insert(
    b: &mut [u8],
    sealed: bool,
    name: &[u8],
    ino: u32,
    ft: u8,
) -> Result<bool, FsError> {
    let end = body(b, sealed);
    let mut at = 0;
    while at + 8 <= end {
        let rec = u16_at(b, at + 4) as usize;
        if rec < 8 || at + rec > end {
            return Ok(false);
        }
        let used = if u32_at(b, at) == 0 { 0 } else { need(b[at + 6] as usize) };
        if used > rec {
            return Err(DAMAGED);
        }
        if rec - used >= need(name.len()) {
            if used == 0 {
                record(b, at, ino, rec, name, ft);
            } else {
                b[at + 4..at + 6].copy_from_slice(&(used as u16).to_le_bytes());
                record(b, at + used, ino, rec - used, name, ft);
            }
            return Ok(true);
        }
        at += rec;
    }
    Ok(false)
}

/// Takes `name` out; the inode it named, or None when the block has none.
pub(super) fn remove(b: &mut [u8], sealed: bool, name: &[u8]) -> Result<Option<u32>, FsError> {
    let end = body(b, sealed);
    let (mut at, mut prev) = (0, None);
    while at + 8 <= end {
        let rec = u16_at(b, at + 4) as usize;
        if rec < 8 || at + rec > end {
            return Ok(None);
        }
        let ino = u32_at(b, at);
        let len = b[at + 6] as usize;
        if ino != 0 && 8 + len > rec {
            return Err(DAMAGED);
        }
        if ino != 0 && &b[at + 8..at + 8 + len] == name {
            match prev {
                Some(p) => {
                    let grown = u16_at(b, p + 4) as usize + rec;
                    let grown = u16::try_from(grown).map_err(|_| DAMAGED)?;
                    b[p + 4..p + 6].copy_from_slice(&grown.to_le_bytes());
                }
                None => b[at..at + 4].copy_from_slice(&0u32.to_le_bytes()),
            }
            return Ok(Some(ino));
        }
        prev = Some(at);
        at += rec;
    }
    Ok(None)
}

/// A block holding no names.
pub(super) fn empty(bytes: usize, sealed: bool) -> Vec<u8> {
    let mut b = vec![0u8; bytes];
    let end = body(&b, sealed);
    b[4..6].copy_from_slice(&(end as u16).to_le_bytes());
    if sealed {
        b[end + 4..end + 6].copy_from_slice(&(TAIL as u16).to_le_bytes());
        b[end + 7] = 0xDE;
    }
    b
}

/// The first block of a new directory: `.` for itself, `..` for its parent.
pub(super) fn first(bytes: usize, sealed: bool, ino: u32, parent: u32) -> Vec<u8> {
    let mut b = empty(bytes, sealed);
    let end = body(&b, sealed);
    record(&mut b, 0, ino, 12, b".", FT_DIR);
    record(&mut b, 12, parent, end - 12, b"..", FT_DIR);
    b
}
