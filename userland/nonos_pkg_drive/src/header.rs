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

//! The header: what the drive is, where each region lies, and the roots the
//! rest is checked against. Bytes 0..256 are signed; past them lie the
//! signatures (layout.rs).
//!
//! ```text
//!   0 magic  8 version  12 role  16 chunk bytes  20 chunks a group
//!   24 table_off  32 table_bytes  40 groups_off  48 groups
//!   56 digests_off  64 data_off  72 data_bytes  80 image_bytes
//!   88 table digest  120 group list digest  152 label  184..256 zero
//! ```

use crate::digest::Digest;
use crate::error::Error;
use crate::layout::*;
use crate::le::{d32_at, u32_at, u64_at};

/// What the drive holds, so a reader finds it by what it is, not by where
/// it is plugged in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    /// Toolchains and other trees, mounted read-only by path.
    Packages = 1,
    /// Model files, opened by their catalogue digest.
    Models = 2,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Header {
    pub role: Role,
    pub table_off: u64,
    pub table_bytes: u64,
    pub groups_off: u64,
    pub groups: u64,
    pub digests_off: u64,
    pub data_off: u64,
    pub data_bytes: u64,
    pub image_bytes: u64,
    pub table_digest: Digest,
    pub groups_digest: Digest,
    pub label: [u8; LABEL_BYTES],
}

/// The table longest: the few thousand paths of a toolchain fit many times.
pub const TABLE_MAX: u64 = 64 * 1024 * 1024;

impl Header {
    /// The header in `b`, its first HEADER_BYTES, checked for shape alone:
    /// its roots are checked as the table and the group list are read.
    pub fn parse(b: &[u8]) -> Result<Header, Error> {
        if b.len() < HEADER_BYTES {
            return Err(Error::Length);
        }
        if b[..8] != MAGIC {
            return Err(Error::Magic);
        }
        let role = match u32_at(b, 12)? {
            1 => Role::Packages,
            2 => Role::Models,
            _ => return Err(Error::Unsupported),
        };
        let fixed = u32_at(b, 8)? == VERSION
            && u64::from(u32_at(b, 16)?) == CHUNK_BYTES
            && u64::from(u32_at(b, 20)?) == GROUP_CHUNKS;
        if !fixed || b[184..SIGNED_BYTES].iter().any(|x| *x != 0) {
            return Err(Error::Unsupported);
        }
        let h = Header {
            role,
            table_off: u64_at(b, 24)?,
            table_bytes: u64_at(b, 32)?,
            groups_off: u64_at(b, 40)?,
            groups: u64_at(b, 48)?,
            digests_off: u64_at(b, 56)?,
            data_off: u64_at(b, 64)?,
            data_bytes: u64_at(b, 72)?,
            image_bytes: u64_at(b, 80)?,
            table_digest: d32_at(b, 88)?,
            groups_digest: d32_at(b, 120)?,
            label: b[152..184].try_into().map_err(|_| Error::Length)?,
        };
        h.geometry().map(|()| h)
    }

    /// Chunks of data, and so chunk digests.
    pub fn chunks(&self) -> u64 {
        chunks(self.data_bytes)
    }

    /// Every region aligned, in order, apart, and the image ending where
    /// the data does.
    fn geometry(&self) -> Result<(), Error> {
        let aligned = [self.table_off, self.groups_off, self.digests_off, self.data_off]
            .iter()
            .all(|o| o % ALIGN == 0);
        let digests = self.chunks().checked_mul(DIGEST_BYTES as u64);
        let ok = aligned
            && self.groups == groups(self.chunks())
            && self.table_off >= HEADER_BYTES as u64
            && (TABLE_HEAD_BYTES as u64..=TABLE_MAX).contains(&self.table_bytes)
            && after(self.table_off, self.table_bytes, self.groups_off)
            && after(self.groups_off, self.groups * DIGEST_BYTES as u64, self.digests_off)
            && digests.is_some_and(|d| after(self.digests_off, d, self.data_off))
            && self.data_off.checked_add(self.data_bytes) == Some(self.image_bytes);
        if ok { Ok(()) } else { Err(Error::Geometry) }
    }

    /// Whether the image fits a drive of `capacity` bytes.
    pub fn fits(&self, capacity: u64) -> bool {
        self.image_bytes <= capacity
    }
}

/// `off + len` ends at or before `next`, without overflow.
fn after(off: u64, len: u64, next: u64) -> bool {
    off.checked_add(len).is_some_and(|end| end <= next)
}
