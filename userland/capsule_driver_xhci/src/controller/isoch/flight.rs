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

//! The batches an isoch endpoint has on its ring, oldest first, at most
//! ISOCH_DEPTH of them. A client held off the core for longer than one
//! batch plays found the ring run dry when it held only the next batch:
//! the device does not wait, so its packets were lost. Kept this deep, the
//! ring plays on while the client is away. Pure, so the host proofs hold it.

/// The most batches on the ring: at about 8 ms each, as the audio class
/// drivers make them at full speed, close to 100 ms.
pub const ISOCH_DEPTH: usize = 12;

/// The event places an isoch stream leaves free for every other endpoint
/// (rings/event/state.rs holds 160): it queues past its first batch only
/// while this many stay free, so a keyboard, a mouse or a disk on the same
/// controller still has a place for its event.
pub const ARMED_RESERVE: usize = 64;

#[derive(Clone, Copy)]
pub struct Flight<T: Copy> {
    batches: [Option<(T, usize)>; ISOCH_DEPTH],
    head: usize,
    len: usize,
    /// The batches queued since the pipe was made, for the slot each takes.
    seq: usize,
}

impl<T: Copy> Flight<T> {
    pub const fn new() -> Self {
        Self { batches: [None; ISOCH_DEPTH], head: 0, len: 0, seq: 0 }
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn is_full(&self) -> bool {
        self.len == ISOCH_DEPTH
    }

    /// The buffer slot the next batch takes: one no batch on the ring uses,
    /// since those on it are the last `len` queued and fewer than
    /// ISOCH_DEPTH while one may be added.
    pub fn next_slot(&self) -> usize {
        self.seq % ISOCH_DEPTH
    }

    /// Add `batch` of `trbs` TRBs, newest. Refused when full.
    pub fn push(&mut self, batch: T, trbs: usize) -> bool {
        if self.is_full() {
            return false;
        }
        self.batches[(self.head + self.len) % ISOCH_DEPTH] = Some((batch, trbs));
        self.len += 1;
        self.seq = self.seq.wrapping_add(1);
        true
    }

    /// The oldest batch, without taking it.
    pub fn oldest(&self) -> Option<T> {
        if self.is_empty() {
            return None;
        }
        self.batches[self.head].map(|(b, _)| b)
    }

    /// Take the oldest batch, which has completed.
    pub fn pop(&mut self) -> Option<T> {
        if self.is_empty() {
            return None;
        }
        let (b, _) = self.batches[self.head].take()?;
        self.head = (self.head + 1) % ISOCH_DEPTH;
        self.len -= 1;
        Some(b)
    }

    /// The TRBs of every batch still on the ring.
    pub fn trbs(&self) -> usize {
        let at = |i: usize| self.batches[(self.head + i) % ISOCH_DEPTH];
        (0..self.len).filter_map(at).map(|(_, n)| n).sum()
    }

    /// Forget every batch: the endpoint was recovered past them.
    pub fn clear(&mut self) {
        self.batches = [None; ISOCH_DEPTH];
        (self.head, self.len) = (0, 0);
    }
}

impl<T: Copy> Default for Flight<T> {
    fn default() -> Self {
        Self::new()
    }
}
