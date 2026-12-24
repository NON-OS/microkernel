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
//! How the tide reads: the engine says which spans it needs next and takes
//! them in order; the reader brings them in meanwhile, by direct NVMe DMA in
//! NONOS or by direct reads on a host, never through a page cache.

use super::SpanBuf;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IoError {
    /// The device or file refused or failed the read.
    Device,
    /// The span lies outside the file of the model.
    Range,
    /// The heap had no room for the buffer the span is read into.
    Memory,
}

pub trait Prefetch {
    /// Starts reading the file range `start..end` into a free buffer. The
    /// tide starts the ranges of at most the unit it is about to compute
    /// and as many after as its reach (`Hooks::reach`, 1 by default), and
    /// takes them in the order it started them.
    fn start(&mut self, start: u64, end: u64);

    /// The oldest started span, once read.
    fn take(&mut self) -> Result<SpanBuf, IoError>;

    /// A buffer the tide is done with, for the reader to fill again.
    fn give(&mut self, buf: SpanBuf);

    /// Reads a small range at once: an embedding row.
    fn read_at(&mut self, offset: u64, out: &mut [u8]) -> Result<(), IoError>;

    /// Bytes read since the reader was made.
    fn bytes_read(&self) -> u64;
}
