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

//! The entry table, checked whole against the header before any entry is
//! given out.
//!
//! ```text
//!   0 count  4 pool_off (= 8 + count * 72)  8 records ...  pool_off pool
//! ```
//!
//! Records are sorted by path, bytewise, with no two alike, so a path
//! entry is found by bisection and the children of a directory lie together.

use alloc::vec::Vec;

use crate::digest;
use crate::entry::{Entry, Kind, HAS_SHA256};
use crate::error::Error;
use crate::header::Header;
use crate::layout::{RECORD_BYTES, TABLE_HEAD_BYTES};
use crate::le::{d32_at, u16_at, u32_at, u64_at};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Table {
    bytes: Vec<u8>,
    count: usize,
}

impl Table {
    /// The table read from `table_off`, if it is the one the header names
    /// and keeps every rule (table_check.rs).
    pub fn check(h: &Header, bytes: Vec<u8>) -> Result<Table, Error> {
        if bytes.len() as u64 != h.table_bytes {
            return Err(Error::Length);
        }
        if digest::table(&bytes) != h.table_digest {
            return Err(Error::Digest);
        }
        let count = u32_at(&bytes, 0)? as usize;
        let pool = count.checked_mul(RECORD_BYTES).and_then(|r| r.checked_add(TABLE_HEAD_BYTES));
        if pool != Some(u32_at(&bytes, 4)? as usize) || pool.is_none_or(|p| p > bytes.len()) {
            return Err(Error::Table("the pool is not after the records"));
        }
        let t = Table { bytes, count };
        crate::table_check::check(&t, h.data_bytes)?;
        Ok(t)
    }

    pub fn len(&self) -> usize {
        self.count
    }

    pub fn is_empty(&self) -> bool {
        self.count == 0
    }

    /// Entry `i`, decoded from a table already checked; Err only when a
    /// record fields break a rule, which check() reports first.
    pub fn entry(&self, i: usize) -> Result<Entry<'_>, Error> {
        let at = i.checked_mul(RECORD_BYTES).and_then(|o| o.checked_add(TABLE_HEAD_BYTES));
        let r = match at.and_then(|a| self.bytes.get(a..a.checked_add(RECORD_BYTES)?)) {
            Some(r) if i < self.count => r,
            _ => return Err(Error::Range),
        };
        let kind = match r[16] {
            1 => Kind::File,
            2 => Kind::Dir,
            3 => Kind::Link,
            _ => return Err(Error::Table("a kind that is none of file, dir, link")),
        };
        let path = self.pool(u32_at(r, 0)?, u32_at(r, 4)?)?;
        let link = self.pool(u32_at(r, 8)?, u32_at(r, 12)?)?;
        let sha256 = if r[17] & HAS_SHA256 != 0 { Some(d32_at(r, 40)?) } else { None };
        if r[17] & !HAS_SHA256 != 0 || u32_at(r, 20)? != 0 {
            return Err(Error::Table("a flag or reserved field set"));
        }
        let (offset, size, mode) = (u64_at(r, 24)?, u64_at(r, 32)?, u16_at(r, 18)?);
        Ok(Entry { path, kind, mode, offset, size, link, sha256 })
    }

    fn pool(&self, off: u32, len: u32) -> Result<&[u8], Error> {
        let start = u32_at(&self.bytes, 4)? as usize;
        let at = start.checked_add(off as usize).ok_or(Error::Table("a string past the pool"))?;
        at.checked_add(len as usize)
            .and_then(|end| self.bytes.get(at..end))
            .ok_or(Error::Table("a string past the pool"))
    }
}
