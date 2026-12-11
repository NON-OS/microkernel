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

//! Opening a drive: the header signatures and serial, then the group list
//! and the table, each read whole and checked before anything else is read.

use alloc::collections::BTreeMap;
use alloc::vec;

use crate::error::Error;
use crate::groups::{Group, Groups};
use crate::header::Header;
use crate::layout::DIGEST_BYTES;
#[cfg(feature = "sig")]
use crate::layout::HEADER_BYTES;
#[cfg(feature = "sig")]
use crate::sig::{verify_header, Keys};
use crate::table::Table;

use super::cache::Cache;
use super::sectors::{read_bytes, Sectors};

/// The digest groups kept at once: 64 KiB each, for 8 GiB of data.
pub const GROUPS_KEPT: usize = 64;

pub struct Drive<S: Sectors> {
    pub(super) dev: S,
    pub header: Header,
    pub(super) groups: Groups,
    pub table: Table,
    pub(super) kept: BTreeMap<u64, Group>,
    pub(super) cache: Cache,
}

/// The bytes of a file on the drive: its offset into the data and its size.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Span {
    pub offset: u64,
    pub size: u64,
}

impl<S: Sectors> Drive<S> {
    /// `capacity`: the bytes of the drive. `floor`: the lowest serial taken for
    /// the role of this drive. `cache`: the bytes of checked chunks read_at keeps.
    #[cfg(feature = "sig")]
    pub fn open(dev: S, capacity: u64, keys: &Keys, floor: u64, cache: usize) -> Result<Self, Error> {
        let mut block = vec![0u8; HEADER_BYTES];
        read_bytes(&dev, 0, &mut block)?;
        let header = verify_header(&block, keys, floor)?;
        Self::with(dev, capacity, header, cache)
    }

    /// The drive from the header block the kernel verified when it kept the
    /// drive (signatures and floor included), never from sector 0, which
    /// may have changed since. The block is still parsed, and the group list
    /// and table are checked against its roots, as `open` does.
    pub fn from_kept_header(dev: S, capacity: u64, block: &[u8], cache: usize) -> Result<Self, Error> {
        Self::with(dev, capacity, Header::parse(block)?, cache)
    }

    fn with(dev: S, capacity: u64, header: Header, cache: usize) -> Result<Self, Error> {
        if !header.fits(capacity) {
            return Err(Error::Geometry);
        }
        let mut list = vec![0u8; header.groups as usize * DIGEST_BYTES];
        read_bytes(&dev, header.groups_off, &mut list)?;
        let groups = Groups::check(&header, &list)?;
        let mut table = vec![0u8; header.table_bytes as usize];
        read_bytes(&dev, header.table_off, &mut table)?;
        let table = Table::check(&header, table)?;
        Ok(Drive { dev, header, groups, table, kept: BTreeMap::new(), cache: Cache::new(cache) })
    }

    /// The file at `path`, if the table has one there.
    pub fn file(&self, path: &[u8]) -> Option<Span> {
        let e = self.table.find(path)?;
        (e.kind == crate::entry::Kind::File).then_some(Span { offset: e.offset, size: e.size })
    }

    /// The file whose catalogue SHA-256 is `sha`.
    pub fn model(&self, sha: &[u8; 32]) -> Option<Span> {
        self.table.by_sha256(sha).map(|e| Span { offset: e.offset, size: e.size })
    }

    /// Bytes of checked chunks held now.
    pub fn cached(&self) -> usize {
        self.cache.held()
    }
}
