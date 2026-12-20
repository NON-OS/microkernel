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

//! The entry sets of an exFAT directory: a File entry, its Stream extension,
//! and the File Name entries that spell the name. A set whose checksum
//! fails, whose parts are missing or out of order, or whose lengths do not
//! add up is passed over whole, as Linux passes it over; the sets around it
//! still read.

use alloc::string::String;
use alloc::vec::Vec;

use super::sum;
use crate::le::{u16_at, u32_at, u64_at};
use crate::FsError;

const FILE: u8 = 0x85;
const STREAM: u8 = 0xC0;
const NAME: u8 = 0xC1;
const ATTR_DIR: u16 = 0x10;
const NO_FAT_CHAIN: u8 = 0x02;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub name: String,
    pub dir: bool,
    /// The first cluster; 0 for an empty file, and for the root.
    pub first: u32,
    /// DataLength: the bytes the stream holds room for.
    pub size: u64,
    /// ValidDataLength: bytes past it read as zero.
    pub valid: u64,
    /// The stream is one run of clusters, with no chain in the table.
    pub contiguous: bool,
}

/// One set, from its File entry and the entries after it.
pub(super) fn set(raw: &[u8]) -> Option<Entry> {
    let s = &raw[32..64];
    if s[0] != STREAM || sum::set(raw) != u16_at(raw, 2) {
        return None;
    }
    let units = s[3] as usize;
    let names = &raw[64..];
    if units == 0 || names.len() < units.div_ceil(15) * 32 {
        return None;
    }
    let mut utf16 = Vec::with_capacity(units);
    for e in names.chunks_exact(32).take(units.div_ceil(15)) {
        if e[0] != NAME {
            return None;
        }
        utf16.extend((0..15).map(|k| u16_at(e, 2 + 2 * k)));
    }
    let name: String =
        char::decode_utf16(utf16.into_iter().take(units)).collect::<Result<_, _>>().ok()?;
    let (valid, size) = (u64_at(s, 8), u64_at(s, 24));
    if valid > size {
        return None;
    }
    Some(Entry {
        name,
        dir: u16_at(raw, 4) & ATTR_DIR != 0,
        first: u32_at(s, 20),
        size,
        valid,
        contiguous: s[1] & NO_FAT_CHAIN != 0,
    })
}

pub(super) fn entries(dir: &[u8]) -> Result<Vec<Entry>, FsError> {
    let mut out = Vec::new();
    let mut i = 0;
    while i + 32 <= dir.len() {
        let kind = dir[i];
        if kind == 0 {
            break;
        }
        // Deleted sets (0x05) and every other kind of entry are passed over.
        if kind != FILE {
            i += 32;
            continue;
        }
        let secondaries = dir[i + 1] as usize;
        let end = i + 32 * (1 + secondaries);
        if !(2..=18).contains(&secondaries) || end > dir.len() {
            i += 32;
            continue;
        }
        if let Some(e) = set(&dir[i..end]) {
            out.push(e);
        }
        i = end;
    }
    Ok(out)
}
