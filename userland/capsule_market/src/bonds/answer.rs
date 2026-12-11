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

//! Settle answers to the bond and work caches' reads, taken before any request:
//! believed only from the registry pid of the settle, with the NSTL magic and the
//! request id in flight.

use alloc::vec::Vec;

use nonos_settle_proto::{async_answer, parse_header, parse_read_reply, ReplyError, OP_READ};

use super::refresh::Ask;
use super::wire::{settle, Bonds};

impl Bonds {
    /// Whether `rx` was the frame of settle, taken here and needing no reply.
    pub fn on_frame(&mut self, sender: u32, rx: &[u8], now_ms: u64) -> bool {
        if parse_header(rx).is_none() || sender == 0 || settle().map(|s| s.1) != Some(sender) {
            return false;
        }
        let Some((req, pid)) = self.pending else { return true };
        let words = match async_answer(rx, sender, pid, OP_READ, req) {
            Err(ReplyError::Stale | ReplyError::Foreign) => return true,
            Ok(body) => parse_read_reply(body),
            Err(ReplyError::Status(_)) => None,
        };
        self.pending = None;
        let ask = self.answered(words, now_ms);
        self.send(ask, now_ms);
        true
    }
}

impl Bonds {
    /// The read in flight answered, or failed (None), in whichever cache
    /// asked it; the next read of either.
    pub(super) fn answered(&mut self, words: Option<Vec<[u8; 32]>>, now_ms: u64) -> Option<Ask> {
        let ask = match self.for_work {
            true => self.work.on_answer(words, now_ms),
            false => self.cache.on_answer(words, now_ms),
        };
        ask.or_else(|| self.next_ask(now_ms))
    }
}
