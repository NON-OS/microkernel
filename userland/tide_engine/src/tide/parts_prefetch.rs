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
//! A model parts as the prefetch of the tide: each started range read in
//! full when it is started, and handed back in the order started.

use super::parts::{PartRead, Parts};
use super::{IoError, Prefetch, SpanBuf};

impl<R: PartRead> Prefetch for Parts<R> {
    fn start(&mut self, start: u64, end: u64) {
        let mut buf = self.free.pop().unwrap_or_default();
        buf.bytes.clear();
        buf.bytes.resize(end.saturating_sub(start) as usize, 0);
        (buf.base, buf.start, buf.len) = (start, 0, buf.bytes.len());
        let r = self.read_into(start, &mut buf.bytes).map(|()| buf);
        self.ready.push_back(r);
    }

    fn take(&mut self) -> Result<SpanBuf, IoError> {
        self.ready.pop_front().unwrap_or(Err(IoError::Device))
    }

    fn give(&mut self, buf: SpanBuf) {
        self.free.push(buf);
    }

    fn read_at(&mut self, offset: u64, out: &mut [u8]) -> Result<(), IoError> {
        self.read_into(offset, out)
    }

    fn bytes_read(&self) -> u64 {
        self.read
    }
}
