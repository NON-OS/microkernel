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

//! One chunk read and checked: its group of digests first (kept, up to
//! GROUPS_KEPT), then the chunk against its digest.

use crate::error::Error;
use crate::groups::Group;
use crate::layout::CHUNK_BYTES;

use super::open::{Drive, GROUPS_KEPT};
use super::sectors::{read_bytes, Sectors};

impl<S: Sectors> Drive<S> {
    /// Chunk `c` length: CHUNK_BYTES, or less for the last.
    pub(super) fn chunk_len(&self, c: u64) -> Result<usize, Error> {
        if c >= self.header.chunks() {
            return Err(Error::Range);
        }
        Ok(core::cmp::min(CHUNK_BYTES, self.header.data_bytes - c * CHUNK_BYTES) as usize)
    }

    fn group(&mut self, g: u64) -> Result<&Group, Error> {
        if !self.kept.contains_key(&g) {
            let (off, len) = self.groups.span(g)?;
            let mut bytes = alloc::vec![0u8; len];
            read_bytes(&self.dev, self.header.digests_off + off, &mut bytes)?;
            let group = self.groups.group(g, &bytes)?;
            if self.kept.len() >= GROUPS_KEPT {
                let first = self.kept.keys().next().copied();
                first.map(|k| self.kept.remove(&k));
            }
            self.kept.insert(g, group);
        }
        self.kept.get(&g).ok_or(Error::Range)
    }

    /// Chunk `c` into `out`, exactly its length, and checked. On Err the
    /// bytes in `out` are zeroed: nothing unchecked is left behind.
    pub(super) fn fetch(&mut self, c: u64, out: &mut [u8]) -> Result<(), Error> {
        let got = self.fetch_unzeroed(c, out);
        if got.is_err() {
            out.fill(0);
        }
        got
    }

    fn fetch_unzeroed(&mut self, c: u64, out: &mut [u8]) -> Result<(), Error> {
        if out.len() != self.chunk_len(c)? {
            return Err(Error::Length);
        }
        read_bytes(&self.dev, self.header.data_off + c * CHUNK_BYTES, out)?;
        self.group(Group::of(c))?.chunk(c, out)
    }
}
