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

//! A mounted FAT volume: the sector source, the geometry its boot sector
//! gave, and the one sector of the allocation table read last, since a
//! chain walks the same sector entry after entry.

use alloc::string::String;
use alloc::vec::Vec;

use super::boot::{parse, Geometry, Width};
use super::dirent::Entry;
use super::{dir, path};
use crate::{cached_bytes, read_at, FsError, Sectors, SECTOR};

pub struct Fat<S: Sectors> {
    dev: S,
    pub(super) geo: Geometry,
    table: Option<(u64, [u8; SECTOR])>,
}

impl<S: Sectors> Fat<S> {
    /// The volume that starts at sector 0 of `dev`.
    pub fn mount(mut dev: S) -> Result<Fat<S>, FsError> {
        let mut bs = [0u8; SECTOR];
        dev.read(0, &mut bs)?;
        let geo = parse(&bs, dev.count().saturating_mul(SECTOR as u64))?;
        Ok(Fat { dev, geo, table: None })
    }

    /// The volume label from the boot sector, or None for a volume with
    /// none (`crate::label`). The extended boot signature 0x29 says the
    /// field is there; it sits at 43 on FAT12 and FAT16 and at 71 on FAT32.
    pub fn label(&mut self) -> Option<String> {
        let mut bs = [0u8; SECTOR];
        self.dev.read(0, &mut bs).ok()?;
        let (sig, at) = match self.geo.width {
            Width::Fat32 => (66, 71),
            _ => (38, 43),
        };
        (bs[sig] == 0x29).then_some(())?;
        crate::label::from_bytes(&bs[at..at + 11])
    }

    pub fn width(&self) -> Width {
        self.geo.width
    }

    pub fn geometry(&self) -> Geometry {
        self.geo
    }

    /// The entry `path` names; the root is a directory with no name.
    pub fn stat(&mut self, path: &str) -> Result<Entry, FsError> {
        path::resolve(self, path)
    }

    pub fn list(&mut self, path: &str) -> Result<Vec<Entry>, FsError> {
        let e = path::resolve(self, path)?;
        if !e.dir {
            return Err(FsError::NotDir);
        }
        dir::entries(self, e.first)
    }

    /// Bytes of the file at `path` from `offset` into `out`; how many.
    pub fn read(&mut self, path: &str, offset: u64, out: &mut [u8]) -> Result<usize, FsError> {
        let e = path::resolve(self, path)?;
        if e.dir {
            return Err(FsError::IsDir);
        }
        super::chain::read_file(self, &e, offset, out)
    }

    pub(super) fn bytes(&mut self, offset: u64, out: &mut [u8]) -> Result<(), FsError> {
        read_at(&mut self.dev, offset, out)
    }

    /// A field of the allocation table, at most 4 bytes, through the cache.
    pub(super) fn table_bytes(&mut self, offset: u64, out: &mut [u8]) -> Result<(), FsError> {
        cached_bytes(&mut self.dev, &mut self.table, offset, out)
    }

    /// The source and the table cache together, for the writer, which must
    /// change both so a later read never sees a stale table sector.
    pub(super) fn parts(&mut self) -> (&mut S, &mut Option<(u64, [u8; SECTOR])>) {
        (&mut self.dev, &mut self.table)
    }

    /// Where data cluster `n` starts.
    pub(super) fn cluster_offset(&self, n: u32) -> u64 {
        self.geo.data_offset + (n as u64 - 2) * self.geo.cluster_bytes as u64
    }
}
