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
//! The bytes of a unit as read: a buffer that starts at a file offset, with the
//! tensors inside it found by their own offsets.

use crate::model::{Store, TensorRef};
use alloc::vec::Vec;

pub struct SpanBuf {
    /// The file offset of `bytes[start]`.
    pub base: u64,
    pub bytes: Vec<u8>,
    /// Where the data begins in `bytes`; a reader that needs aligned memory
    /// starts it at an aligned address inside a larger allocation.
    pub start: usize,
    pub len: usize,
}

impl SpanBuf {
    pub fn new() -> SpanBuf {
        SpanBuf { base: 0, bytes: Vec::new(), start: 0, len: 0 }
    }

    /// Whether the buffer holds the whole of `t`.
    pub fn holds(&self, t: &TensorRef) -> bool {
        t.offset >= self.base && t.end() <= self.base + self.len as u64
    }

    pub fn data(&self) -> &[u8] {
        &self.bytes[self.start..self.start + self.len]
    }
}

impl Default for SpanBuf {
    fn default() -> SpanBuf {
        SpanBuf::new()
    }
}

impl Store for SpanBuf {
    fn bytes(&self, t: &TensorRef) -> &[u8] {
        let at = (t.offset - self.base) as usize;
        &self.data()[at..at + t.bytes as usize]
    }
}
