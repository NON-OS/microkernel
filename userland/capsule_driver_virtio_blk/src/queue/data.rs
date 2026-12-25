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

//! The data buffer, which the driver touches only while no request holds
//! it, and empties with volatile writes the compiler keeps, each range
//! moved at once (nonos_virtio `mmio/bulk.rs`).

use nonos_virtio::Mmio;

use super::layout::Queue;

/// Zero the first `len` bytes of `m`, at most its length.
pub(super) fn wipe(m: Mmio, len: usize) {
    m.zero(0, len.min(m.len()));
}

impl Queue {
    /// Put a write's data in the buffer. False, with nothing copied, while
    /// a request holds the buffer or when the data is larger than it.
    pub fn fill(&mut self, src: &[u8]) -> bool {
        let m = self.data.view;
        if !self.idle() || src.len() > m.len() {
            return false;
        }
        m.write_bytes(0, src);
        true
    }

    /// Copy the answered read's first `out.len()` bytes out. False while a
    /// request holds the buffer or when `out` is larger than it.
    pub fn take(&self, out: &mut [u8]) -> bool {
        let (m, n) = (self.data.view, out.len());
        if !self.idle() || n > m.len() {
            return false;
        }
        m.read_bytes(0, out);
        true
    }
}
