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

//! The group list, checked once against the header, and a group of chunk
//! digests checked against it when a reader first needs one.

use alloc::vec::Vec;

use crate::digest::{self, Digest};
use crate::error::Error;
use crate::header::Header;
use crate::layout::{CHUNK_BYTES, DIGEST_BYTES, GROUP_CHUNKS};
use crate::le::d32_at;

/// The digest of every group, checked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Groups {
    list: Vec<Digest>,
    chunks: u64,
}

impl Groups {
    /// The list read from `groups_off`, held to the digest of the header.
    pub fn check(h: &Header, bytes: &[u8]) -> Result<Groups, Error> {
        if bytes.len() as u64 != h.groups * DIGEST_BYTES as u64 {
            return Err(Error::Length);
        }
        if digest::groups(bytes) != h.groups_digest {
            return Err(Error::Digest);
        }
        let list = (0..bytes.len() / DIGEST_BYTES).map(|i| d32_at(bytes, i * DIGEST_BYTES)).collect::<Result<_, _>>()?;
        Ok(Groups { list, chunks: h.chunks() })
    }

    /// Group `g` place on the drive, as an offset from `digests_off`, and
    /// its length: whole groups, the last as short as its chunks.
    pub fn span(&self, g: u64) -> Result<(u64, usize), Error> {
        if g >= self.list.len() as u64 {
            return Err(Error::Range);
        }
        let n = core::cmp::min(GROUP_CHUNKS, self.chunks.saturating_sub(g * GROUP_CHUNKS));
        if n == 0 {
            return Err(Error::Range);
        }
        Ok((g * CHUNK_BYTES, n as usize * DIGEST_BYTES))
    }

    /// Group `g` chunk digests, read from its span, if they are its.
    pub fn group(&self, g: u64, bytes: &[u8]) -> Result<Group, Error> {
        let (_, len) = self.span(g)?;
        if bytes.len() != len {
            return Err(Error::Length);
        }
        if digest::group(bytes) != self.list[g as usize] {
            return Err(Error::Digest);
        }
        Ok(Group { first: g * GROUP_CHUNKS, digests: bytes.to_vec() })
    }
}

/// The chunk digests of one group, checked: what a reader keeps to check chunks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Group {
    first: u64,
    digests: Vec<u8>,
}

impl Group {
    /// The group chunk `c` belongs to.
    pub fn of(c: u64) -> u64 {
        c / GROUP_CHUNKS
    }

    /// Chunk `c` bytes, if they are the ones its digest names. The last
    /// chunk is as short as the data; every other is CHUNK_BYTES.
    pub fn chunk(&self, c: u64, bytes: &[u8]) -> Result<(), Error> {
        let i = c.checked_sub(self.first).ok_or(Error::Range)? as usize;
        if i >= self.digests.len() / DIGEST_BYTES {
            return Err(Error::Range);
        }
        if bytes.is_empty() || bytes.len() as u64 > CHUNK_BYTES {
            return Err(Error::Length);
        }
        if digest::chunk(bytes) != d32_at(&self.digests, i * DIGEST_BYTES)? {
            return Err(Error::Digest);
        }
        Ok(())
    }
}
