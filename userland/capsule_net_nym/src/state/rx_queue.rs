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

//! Messages delivered by the mixnet and not yet collected by the reader.

use alloc::collections::VecDeque;
use alloc::vec::Vec;

/// Messages taken off the queue, whole, in part or as batched records.
#[path = "rx_take.rs"]
mod take;

/// What a read took, put back when its answer never reached the reader.
#[path = "rx_put_back.rs"]
mod put_back;

/// Messages held for a reader that has not collected them yet.
///
/// A response arrives as many messages, and the reader only asks between its
/// own writes, so a whole page can queue up before anything is taken. When
/// this fills the oldest is dropped, and dropping the oldest of a byte stream
/// leaves a hole the far end will never resend: everything after it waits for
/// bytes that are gone. Sized so that filling it means the reader has stopped
/// reading, not that the answer was large.
pub const RX_DEPTH: usize = 256;

/// Bytes the queue may hold across its messages. The count alone bounds
/// nothing when one reassembled message can run to half a megabyte.
pub const RX_BYTES_MAX: usize = 2 * 1024 * 1024;

struct Queued {
    bytes: Vec<u8>,
    /// The rest of a message whose front was already handed over.
    cont: bool,
}

/// What one read takes off the front of the queue.
pub struct Part {
    pub bytes: Vec<u8>,
    /// These bytes continue a message an earlier read began.
    pub cont: bool,
    /// The message goes on past these bytes; the rest is still queued.
    pub more: bool,
}

pub struct RxQueue {
    items: VecDeque<Queued>,
    bytes: usize,
}

impl Default for RxQueue {
    fn default() -> Self {
        Self::new()
    }
}

impl RxQueue {
    pub const fn new() -> Self {
        Self { items: VecDeque::new(), bytes: 0 }
    }

    /// Messages held.
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// Whether nothing is held.
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// Bytes held across them.
    pub fn bytes(&self) -> usize {
        self.bytes
    }

    /// Whether a message of `len` bytes would be queued with nothing
    /// dropped to make room for it.
    pub fn room_for(&self, len: usize) -> bool {
        self.items.len() < RX_DEPTH && self.bytes.saturating_add(len) <= RX_BYTES_MAX
    }

    /// Queue one delivered message, making room by dropping the oldest.
    ///
    /// A message larger than the whole queue may hold is refused rather than
    /// let it empty the queue for nothing. Returns whether it was kept.
    pub fn push(&mut self, body: Vec<u8>) -> bool {
        if body.len() > RX_BYTES_MAX {
            return false;
        }
        while self.items.len() >= RX_DEPTH || self.bytes.saturating_add(body.len()) > RX_BYTES_MAX {
            let Some(gone) = self.items.pop_front() else { break };
            self.bytes = self.bytes.saturating_sub(gone.bytes.len());
        }
        self.bytes = self.bytes.saturating_add(body.len());
        self.items.push_back(Queued { bytes: body, cont: false });
        true
    }
}
