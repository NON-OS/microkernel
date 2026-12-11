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

//! A file bytes straight into the buffer of the caller, as the layers of a model are
//! read once a wave: a whole chunk is read and checked in place, the edges
//! through one chunk of scratch, and nothing is kept but digest groups.

use alloc::vec;

use crate::error::Error;
use crate::layout::CHUNK_BYTES;

use super::open::{Drive, Span};
use super::read::copy;
use super::sectors::Sectors;

impl<S: Sectors> Drive<S> {
    /// As read_at, without the cache. On Err, `out[..n]` holds no byte that
    /// was not checked: a chunk that fails is zeroed where it was read.
    pub fn stream_at(&mut self, f: Span, at: u64, out: &mut [u8]) -> Result<usize, Error> {
        let n = core::cmp::min(out.len() as u64, f.size.saturating_sub(at)) as usize;
        let mut done = 0;
        let mut scratch = vec![];
        while done < n {
            let pos = f.offset + at + done as u64;
            let (c, within) = (pos / CHUNK_BYTES, (pos % CHUNK_BYTES) as usize);
            let len = self.chunk_len(c)?;
            if within == 0 && n - done >= len {
                self.fetch(c, &mut out[done..done + len])?;
                done += len;
                continue;
            }
            scratch.resize(len, 0);
            self.fetch(c, &mut scratch)?;
            done += copy(&scratch, within, &mut out[done..n]);
        }
        Ok(n)
    }
}
