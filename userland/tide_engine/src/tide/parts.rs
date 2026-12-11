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
//! The files of a model read as the one span the engine sees, a range at a time
//! and in order, from any source that reads the bytes of a part at an offset: a
//! host files, or the data volume of NONOS. Reads happen when the tide starts
//! them, so the source needs no thread of its own.

use super::{IoError, Prefetch, SpanBuf};
use crate::gguf::{Gguf, GgufError};
use alloc::collections::VecDeque;
use alloc::vec::Vec;

pub trait PartRead {
    /// Reads up to `out.len()` bytes of part `part` from `offset`; the
    /// bytes read, 0 at the end of the part.
    fn read(&mut self, part: usize, offset: u64, out: &mut [u8]) -> Result<usize, IoError>;
}

#[derive(Debug, PartialEq, Eq)]
pub enum HeadError {
    Io(IoError),
    Gguf(GgufError),
}

pub struct Parts<R> {
    reader: R,
    /// (start in the span, length) of each part.
    parts: Vec<(u64, u64)>,
    ready: VecDeque<Result<SpanBuf, IoError>>,
    free: Vec<SpanBuf>,
    read: u64,
}

impl<R: PartRead> Parts<R> {
    pub fn new(reader: R, lens: &[u64]) -> Parts<R> {
        let parts = Gguf::part_starts(lens).into_iter().zip(lens.iter().copied()).collect();
        Parts { reader, parts, ready: VecDeque::new(), free: Vec::new(), read: 0 }
    }

    /// Part `part` header, read until it parses.
    pub fn head(&mut self, part: usize) -> Result<Gguf, HeadError> {
        let (start, len) = *self.parts.get(part).ok_or(HeadError::Io(IoError::Range))?;
        let mut size = 1u64 << 20;
        loop {
            size = size.min(len);
            let mut head = alloc::vec![0u8; size as usize];
            self.read_at(start, &mut head).map_err(HeadError::Io)?;
            match Gguf::parse(&head) {
                Err(GgufError::Short) if size < len => size *= 4,
                r => return r.map_err(HeadError::Gguf),
            }
        }
    }

    /// The bytes of the span from `start` into `out`; bytes between parts are
    /// zero.
    pub fn read_into(&mut self, start: u64, out: &mut [u8]) -> Result<(), IoError> {
        let end = start.checked_add(out.len() as u64).ok_or(IoError::Range)?;
        if self.parts.last().is_none_or(|(s, l)| end > s + l) {
            return Err(IoError::Range);
        }
        out.fill(0);
        for (k, (s, l)) in self.parts.clone().into_iter().enumerate() {
            let (from, to) = (start.max(s), end.min(s + l));
            let mut at = from;
            while at < to {
                let into = &mut out[(at - start) as usize..(to - start) as usize];
                match self.reader.read(k, at - s, into)? {
                    0 => return Err(IoError::Range),
                    n => at += n as u64,
                }
            }
        }
        self.read += end - start;
        Ok(())
    }

    /// The whole length of the span, the end of the last part.
    pub fn len(&self) -> u64 {
        self.parts.last().map_or(0, |(s, l)| s + l)
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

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
