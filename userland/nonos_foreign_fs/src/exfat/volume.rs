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

//! A mounted exFAT volume: the sector source, the geometry its boot region
//! gave, and the one sector of the allocation table read last.

use alloc::vec::Vec;

use super::boot::{self, Geometry};
use super::entry::Entry;
use super::{chain, dir, path};
use crate::{cached_bytes, read_at, FsError, Sectors, SECTOR};

pub struct ExFat<S: Sectors> {
    dev: S,
    pub(super) geo: Geometry,
    table: Option<(u64, [u8; SECTOR])>,
}

impl<S: Sectors> ExFat<S> {
    /// The volume that starts at sector 0 of `dev`.
    pub fn mount(mut dev: S) -> Result<ExFat<S>, FsError> {
        let geo = boot::read(&mut dev)?;
        Ok(ExFat { dev, geo, table: None })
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
        dir::list(self, &e)
    }

    /// Bytes of the file at `path` from `offset` into `out`; how many.
    /// Bytes past the valid length of the stream read as zero.
    pub fn read(&mut self, path: &str, offset: u64, out: &mut [u8]) -> Result<usize, FsError> {
        let e = path::resolve(self, path)?;
        if e.dir {
            return Err(FsError::IsDir);
        }
        if offset >= e.size || out.is_empty() {
            return Ok(0);
        }
        let want = (e.size - offset).min(out.len() as u64) as usize;
        let cl = self.geo.cluster_bytes as u64;
        let stored = e.valid.saturating_sub(offset).min(want as u64) as usize;
        let run =
            chain::clusters(self, e.first, e.valid.div_ceil(cl) as usize, e.contiguous, true)?;
        let mut done = 0;
        while done < stored {
            let at = offset + done as u64;
            let within = at % cl;
            let n = ((cl - within) as usize).min(stored - done);
            let start = self.cluster_offset(run[(at / cl) as usize]) + within;
            self.bytes(start, &mut out[done..done + n])?;
            done += n;
        }
        out[stored..want].fill(0);
        Ok(want)
    }

    pub(super) fn bytes(&mut self, offset: u64, out: &mut [u8]) -> Result<(), FsError> {
        read_at(&mut self.dev, offset, out)
    }

    /// Bytes of the allocation table, through a one-sector cache.
    pub(super) fn table_bytes(&mut self, offset: u64, out: &mut [u8]) -> Result<(), FsError> {
        cached_bytes(&mut self.dev, &mut self.table, offset, out)
    }

    pub(super) fn dev_mut(&mut self) -> &mut S {
        &mut self.dev
    }

    /// Drops the cached table sector after the writer changed the table.
    pub(super) fn forget_table(&mut self) {
        self.table = None;
    }

    pub(super) fn cluster_offset(&self, n: u32) -> u64 {
        self.geo.heap_offset + (n as u64 - 2) * self.geo.cluster_bytes as u64
    }
}
