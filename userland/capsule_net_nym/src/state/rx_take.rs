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

//! Taking messages off the queue: one whole (`take`), one cut to a limit
//! with the rest kept (`take_part`), or as many as fit written into one read
//! as records (`fill_records`).

use alloc::vec::Vec;

use super::{Part, Queued, RxQueue};
use crate::protocol::batch::{put_record, FLAG_CONT, FLAG_MORE, RECORD_HEADER};

impl RxQueue {
    /// Take at most `limit` bytes of the next message, leaving the rest where
    /// a later read will find it.
    ///
    /// A reply is whatever the far end had to say and can be larger than one
    /// reply carries. Taking it whole or not at all meant a message that did
    /// not fit was popped and thrown away, and it was the long ones that did
    /// not fit: the acknowledgements and the small answers arrived, the page
    /// bodies were destroyed one hop from the reader.
    pub fn take(&mut self, limit: usize) -> Option<Vec<u8>> {
        self.take_part(limit).map(|part| part.bytes)
    }

    /// As `take`, also saying whether the bytes begin, continue or end a
    /// message. A reader handed the front of a message has to know the rest
    /// is coming, or it reads the front as the whole and the rest as noise.
    pub fn take_part(&mut self, limit: usize) -> Option<Part> {
        if limit == 0 {
            return None;
        }
        let mut item = self.items.pop_front()?;
        self.bytes = self.bytes.saturating_sub(item.bytes.len());
        let more = item.bytes.len() > limit;
        if more {
            let rest = item.bytes.split_off(limit);
            self.bytes = self.bytes.saturating_add(rest.len());
            self.items.push_front(Queued { bytes: rest, cont: true });
        }
        Some(Part { bytes: item.bytes, cont: item.cont, more })
    }

    /// Move as many messages as fit into `out` as records, each a flag byte,
    /// a length and the bytes, and return how much of `out` was written.
    ///
    /// One read carries many messages: at one message a read, an answer that
    /// arrived as sixty messages would take sixty round trips through every
    /// capsule between the gateway and the reader. A message that does not
    /// fit in the room left goes as its front, flagged as continuing, unless
    /// something is already written: then it waits whole for the next read.
    pub fn fill_records(&mut self, out: &mut [u8]) -> usize {
        let mut at = 0usize;
        loop {
            let room = out.len().saturating_sub(at).saturating_sub(RECORD_HEADER);
            if room == 0 {
                return at;
            }
            if self.is_empty() {
                return at;
            }
            let Some(front) = self.items.front() else { return at };
            if at > 0 && front.bytes.len() > room {
                return at;
            }
            let Some(part) = self.take_part(room) else { return at };
            let mut flags = 0u8;
            if part.cont {
                flags |= FLAG_CONT;
            }
            if part.more {
                flags |= FLAG_MORE;
            }
            match put_record(out, at, flags, &part.bytes) {
                Some(next) => at = next,
                None => return at,
            }
        }
    }
}
