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

//! Walks the unread part of a ring packet by packet, the way the CP will:
//! a header, then the body dwords it counts, across the wrap. A ring whose
//! words do not frame into whole packets is refused before the doorbell.

use super::error::FrameError;
use super::pm4::{decode, Header};
use super::pointers::Ring;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Frame {
    /// The ring index of the header.
    pub at: u32,
    pub header: Header,
}

/// Calls `each` for every packet between `rptr` and `wptr`, in order, and
/// returns how many there were.
pub fn frames(ring: &Ring, buf: &[u32], mut each: impl FnMut(Frame)) -> Result<usize, FrameError> {
    if buf.len() != ring.size() as usize {
        return Err(FrameError::BufferSize { have: buf.len(), want: ring.size() });
    }
    let mask = ring.size() - 1;
    let mut at = ring.rptr();
    let mut left = ring.used();
    let mut count = 0;
    while left > 0 {
        let header = decode(buf[at as usize]).map_err(|error| FrameError::Header { at, error })?;
        if header.body >= left {
            return Err(FrameError::Truncated { at, body: header.body, left: left - 1 });
        }
        each(Frame { at, header });
        count += 1;
        left -= 1 + header.body;
        at = (at + 1 + header.body) & mask;
    }
    Ok(count)
}
