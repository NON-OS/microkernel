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

//! What waits for a session's reader, and the session's key wiped on close.

use alloc::vec::Vec;

use super::types::Session;

impl Session {
    pub fn push(&mut self, body: Vec<u8>) {
        let _ = self.rx.push(body);
    }

    /// Whether a message of `len` bytes would reach the reader with no
    /// older one dropped for it.
    pub fn room_for(&self, len: usize) -> bool {
        self.rx.room_for(len)
    }

    /// Messages and bytes waiting for the reader.
    pub fn backlog(&self) -> (usize, usize) {
        (self.rx.len(), self.rx.bytes())
    }

    /// Take at most `limit` bytes of the next message, leaving the rest where
    /// a later read will find it. See `RxQueue::take`.
    pub fn take(&mut self, limit: usize) -> Option<Vec<u8>> {
        self.rx.take(limit)
    }

    /// As `take`, saying whether the bytes begin, continue or end a message.
    pub fn take_part(&mut self, limit: usize) -> Option<super::super::rx_queue::Part> {
        self.rx.take_part(limit)
    }

    /// Put back what a read took whose answer never reached the reader.
    pub fn put_back(&mut self, bytes: Vec<u8>, cont: bool, more: bool) {
        self.rx.put_back(bytes, cont, more);
    }

    /// Put back the records of a batched read whose answer never arrived.
    pub fn put_back_records(&mut self, out: &[u8]) {
        self.rx.put_back_records(out);
    }

    /// Move as many queued messages as fit into `out`, as records. See
    /// `RxQueue::fill_records`.
    pub fn fill_records(&mut self, out: &mut [u8]) -> usize {
        self.rx.fill_records(out)
    }

    pub fn zeroize(&mut self) {
        self.key.fill(0);
    }
}
