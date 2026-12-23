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
//! A Prefetch over a file held in memory, reading spans in the order asked
//! as a drive would, and counting what it read.

use std::collections::VecDeque;
use tide_engine::tide::{IoError, Prefetch, SpanBuf};

pub struct Memory<'a> {
    pub file: &'a [u8],
    queued: VecDeque<(u64, u64)>,
    read: u64,
    /// Most spans ever started and not yet taken.
    pub most_in_flight: usize,
}

impl<'a> Memory<'a> {
    pub fn new(file: &'a [u8]) -> Memory<'a> {
        Memory { file, queued: VecDeque::new(), read: 0, most_in_flight: 0 }
    }

    /// Spans started and not yet taken.
    pub fn waiting(&self) -> usize {
        self.queued.len()
    }
}

impl Prefetch for Memory<'_> {
    fn start(&mut self, start: u64, end: u64) {
        self.queued.push_back((start, end));
        self.most_in_flight = self.most_in_flight.max(self.queued.len());
    }

    fn take(&mut self) -> Result<SpanBuf, IoError> {
        let (start, end) = self.queued.pop_front().ok_or(IoError::Device)?;
        let bytes = self.file.get(start as usize..end as usize).ok_or(IoError::Range)?.to_vec();
        self.read += end - start;
        Ok(SpanBuf { base: start, len: bytes.len(), bytes, start: 0 })
    }

    fn give(&mut self, _buf: SpanBuf) {}

    fn read_at(&mut self, offset: u64, out: &mut [u8]) -> Result<(), IoError> {
        let src =
            self.file.get(offset as usize..offset as usize + out.len()).ok_or(IoError::Range)?;
        out.copy_from_slice(src);
        self.read += out.len() as u64;
        Ok(())
    }

    fn bytes_read(&self) -> u64 {
        self.read
    }
}
