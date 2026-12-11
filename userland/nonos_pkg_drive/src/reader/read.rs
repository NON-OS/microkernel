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

//! A file bytes through the cache: each chunk read once, checked, kept;
//! a later read of it is a copy.

use alloc::vec;

use crate::error::Error;
use crate::layout::CHUNK_BYTES;

use super::open::{Drive, Span};
use super::sectors::Sectors;

impl<S: Sectors> Drive<S> {
    /// Up to `out.len()` bytes of `f` from `at`; how many, 0 at the end.
    pub fn read_at(&mut self, f: Span, at: u64, out: &mut [u8]) -> Result<usize, Error> {
        let n = core::cmp::min(out.len() as u64, f.size.saturating_sub(at)) as usize;
        let mut done = 0;
        while done < n {
            let pos = f.offset + at + done as u64;
            let (c, within) = (pos / CHUNK_BYTES, (pos % CHUNK_BYTES) as usize);
            if self.cache.get(c).is_none() {
                let mut bytes = vec![0u8; self.chunk_len(c)?];
                self.fetch(c, &mut bytes)?;
                self.cache.put(c, bytes.clone());
                done += copy(&bytes, within, &mut out[done..n]);
                continue;
            }
            let held = self.cache.get(c).ok_or(Error::Range)?;
            done += copy(held, within, &mut out[done..n]);
        }
        Ok(n)
    }
}

/// Bytes of `chunk` from `within` into `out`, as many as both hold.
pub(super) fn copy(chunk: &[u8], within: usize, out: &mut [u8]) -> usize {
    let k = core::cmp::min(chunk.len().saturating_sub(within), out.len());
    out[..k].copy_from_slice(&chunk[within..within + k]);
    k
}
