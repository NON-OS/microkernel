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

//! The partition table of a drive: MBR or GPT, read into the extents a
//! volume reader is then handed through a `Window`. An empty list means no
//! table, so the volume, if any, starts at sector 0, as on a floppy or a
//! stick formatted whole.

mod crc32;
mod gpt;
mod mbr;
mod window;

use alloc::vec::Vec;

pub use window::Window;

use crate::{FsError, Sectors, SECTOR};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// The type byte of an MBR entry.
    Mbr(u8),
    /// The type GUID of a GPT entry, as stored.
    Gpt([u8; 16]),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Partition {
    /// The entry it came from, from 0.
    pub index: u32,
    pub first: u64,
    pub sectors: u64,
    pub kind: Kind,
}

/// The MBR type that says a GPT follows.
const PROTECTIVE: u8 = 0xEE;

pub fn partitions<S: Sectors>(dev: &mut S) -> Result<Vec<Partition>, FsError> {
    let mut lba0 = [0u8; SECTOR];
    dev.read(0, &mut lba0)?;
    if lba0[510] != 0x55 || lba0[511] != 0xAA {
        return Ok(Vec::new());
    }
    let entries = mbr::entries(&lba0, dev.count());
    if entries.iter().any(|p| p.kind == Kind::Mbr(PROTECTIVE)) {
        return gpt::partitions(dev);
    }
    Ok(entries)
}

/// Whether sector 0 is an MBR, its four status bytes as a table holds
/// them, that names a partition reaching past the end of the drive.
/// `partitions` takes such a sector for no table, since a volume formatted
/// whole also ends in 0x55AA; a caller that then finds no volume on the
/// whole drive has a damaged table, not an unknown one.
pub fn reaches_past_end<S: Sectors>(dev: &mut S) -> bool {
    let mut lba0 = [0u8; SECTOR];
    if dev.read(0, &mut lba0).is_err() || lba0[510] != 0x55 || lba0[511] != 0xAA {
        return false;
    }
    mbr::past_end(&lba0, dev.count())
}
