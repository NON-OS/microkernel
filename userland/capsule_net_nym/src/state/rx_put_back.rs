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

//! Putting back what a read took when its answer never reached the reader:
//! the reader had given up waiting, and the kernel dropped the answer. The
//! bytes go back to the front, as they were taken, so the reader's next
//! read gets them, and nothing is lost between the two.
//!
//! No crate paths here, so the host proofs mount this file as it is.

use alloc::vec::Vec;

use super::{Queued, RxQueue};
use crate::protocol::batch::{FLAG_CONT, FLAG_MORE, RECORD_HEADER};

impl RxQueue {
    /// Put `bytes` back at the front: `cont` and `more` as the read took
    /// them. Bytes cut from a longer message rejoin the rest left queued.
    pub fn put_back(&mut self, bytes: Vec<u8>, cont: bool, more: bool) {
        self.bytes = self.bytes.saturating_add(bytes.len());
        match self.items.front_mut() {
            Some(front) if more => {
                let mut whole = bytes;
                whole.extend_from_slice(&front.bytes);
                front.bytes = whole;
                front.cont = cont;
            }
            _ => self.items.push_front(Queued { bytes, cont }),
        }
    }

    /// Put back the records a batched read wrote into `out`, in order.
    pub fn put_back_records(&mut self, out: &[u8]) {
        let mut records = Vec::new();
        let mut at = 0usize;
        while let Some(head) = out.get(at..at + RECORD_HEADER) {
            let len = u32::from_le_bytes([head[1], head[2], head[3], head[4]]) as usize;
            let Some(bytes) = out.get(at + RECORD_HEADER..at + RECORD_HEADER + len) else { break };
            records.push((head[0], bytes));
            at += RECORD_HEADER + len;
        }
        for (flags, bytes) in records.into_iter().rev() {
            self.put_back(bytes.to_vec(), flags & FLAG_CONT != 0, flags & FLAG_MORE != 0);
        }
    }
}
