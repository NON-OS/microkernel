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

//! The data written a chunk at a time, the digest of each chunk taken as it goes.

use std::io::{self, Write};

use crate::digest;
use crate::layout::CHUNK_BYTES;

pub struct Chunker<W: Write> {
    out: W,
    buf: Vec<u8>,
    pub digests: Vec<u8>,
    pub written: u64,
}

impl<W: Write> Chunker<W> {
    pub fn new(out: W) -> Self {
        Chunker { out, buf: Vec::with_capacity(CHUNK_BYTES as usize), digests: Vec::new(), written: 0 }
    }

    pub fn push(&mut self, mut bytes: &[u8]) -> io::Result<()> {
        while !bytes.is_empty() {
            let room = CHUNK_BYTES as usize - self.buf.len();
            let take = room.min(bytes.len());
            self.buf.extend_from_slice(&bytes[..take]);
            bytes = &bytes[take..];
            if self.buf.len() == CHUNK_BYTES as usize {
                self.flush_chunk()?;
            }
        }
        Ok(())
    }

    /// Zeroes up to data offset `to`: the gap before the next file.
    pub fn pad_to(&mut self, to: u64) -> io::Result<()> {
        let n = to.saturating_sub(self.written + self.buf.len() as u64);
        self.push(&vec![0u8; n as usize])
    }

    fn flush_chunk(&mut self) -> io::Result<()> {
        self.digests.extend_from_slice(&digest::chunk(&self.buf));
        self.out.write_all(&self.buf)?;
        self.written += self.buf.len() as u64;
        self.buf.clear();
        Ok(())
    }

    /// The last chunk, as short as it is; then the digests.
    pub fn finish(mut self) -> io::Result<Vec<u8>> {
        if !self.buf.is_empty() {
            self.flush_chunk()?;
        }
        self.out.flush()?;
        Ok(self.digests)
    }
}
