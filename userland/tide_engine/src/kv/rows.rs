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
//! One layer keys or values: a row per position, in the format of a cache.

use super::KvFormat;
use alloc::vec::Vec;

pub struct Rows {
    bytes: Vec<u8>,
    row: usize,
}

impl Rows {
    pub fn new(f: &KvFormat) -> Rows {
        Rows { bytes: Vec::new(), row: f.row_bytes() }
    }

    pub fn len(&self) -> usize {
        self.bytes.len() / self.row
    }

    /// Room for `rows` rows asked of the allocator now, so storing them
    /// later never grows the buffer; false when the heap has no room.
    pub fn reserve(&mut self, rows: usize) -> bool {
        let want = rows.saturating_mul(self.row);
        want <= self.bytes.capacity()
            || self.bytes.try_reserve_exact(want - self.bytes.len()).is_ok()
    }

    /// Stores row `at`, appending or overwriting, and forgets those after.
    pub fn put(&mut self, f: &KvFormat, at: usize, x: &[f32]) {
        assert!(at <= self.len(), "KV position written past the cache's end");
        self.bytes.truncate(at * self.row);
        self.bytes.resize((at + 1) * self.row, 0);
        f.encode(x, &mut self.bytes[at * self.row..]);
    }

    pub fn get(&self, at: usize) -> &[u8] {
        &self.bytes[at * self.row..(at + 1) * self.row]
    }

    pub fn truncate(&mut self, len: usize) {
        self.bytes.truncate(len * self.row);
    }

    /// The first `len` rows' bytes, as an image holds them.
    pub fn raw(&self, len: usize) -> &[u8] {
        &self.bytes[..len * self.row]
    }

    pub fn from_raw(f: &KvFormat, raw: &[u8]) -> Rows {
        Rows { bytes: raw.to_vec(), row: f.row_bytes() }
    }

    /// The rows an image holds, their room asked of the allocator with a
    /// call that can fail: None when the heap has no room.
    pub fn try_from_raw(f: &KvFormat, raw: &[u8]) -> Option<Rows> {
        let mut bytes = Vec::new();
        bytes.try_reserve_exact(raw.len()).ok()?;
        bytes.extend_from_slice(raw);
        Some(Rows { bytes, row: f.row_bytes() })
    }

    pub fn bytes(&self) -> usize {
        self.bytes.len()
    }
}
