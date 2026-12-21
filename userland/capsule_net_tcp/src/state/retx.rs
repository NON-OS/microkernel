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

//! `RetxQueue`: sent segments in order; `ack` drops those wholly at or below
//! SND.UNA, a FIN counting one. It also holds the one retransmission timer
//! of the connection, run as RFC 6298 section 5 says: started by a send when
//! it is not running, restarted by an ACK of new data, stopped once nothing
//! is outstanding. The send time of each segment is kept apart from it, for
//! the RTT sample of a segment sent once.

use alloc::collections::VecDeque;
use alloc::vec::Vec;

use crate::tcp::{seq, FLAG_FIN};

pub struct RetxSeg {
    pub seq: u32,
    pub flags: u8,
    pub data: Vec<u8>,
    pub sent_ms: u64,
    pub xmits: u8,
}

pub struct RetxQueue {
    segs: VecDeque<RetxSeg>,
    timer_ms: Option<u64>,
}

impl Default for RetxQueue {
    fn default() -> Self {
        Self::new()
    }
}

impl RetxQueue {
    pub const fn new() -> Self {
        RetxQueue { segs: VecDeque::new(), timer_ms: None }
    }

    pub fn is_empty(&self) -> bool {
        self.segs.is_empty()
    }

    /// Queue a segment sent at its `sent_ms`; the timer starts if it is not
    /// running (RFC 6298 5.1).
    pub fn push(&mut self, seg: RetxSeg) {
        self.timer_ms.get_or_insert(seg.sent_ms);
        self.segs.push_back(seg);
    }

    /// Whether the timer has run `rto_ms` since it last started.
    pub fn due(&self, now: u64, rto_ms: u64) -> bool {
        self.timer_ms.is_some_and(|at| now >= at.saturating_add(rto_ms))
    }

    /// Start the timer again at `now`, as an expiry does (RFC 6298 5.6).
    pub fn restart(&mut self, now: u64) {
        if !self.segs.is_empty() {
            self.timer_ms = Some(now);
        }
    }

    pub fn oldest_mut(&mut self) -> Option<&mut RetxSeg> {
        self.segs.front_mut()
    }

    /// Drop what `una` acknowledges. New data acknowledged restarts the timer
    /// at `now`, or stops it once nothing is outstanding (RFC 6298 5.2, 5.3).
    pub fn ack(&mut self, una: u32, now: u64) -> usize {
        let mut acked = 0;
        while let Some(front) = self.segs.front() {
            let fin = if front.flags & FLAG_FIN != 0 { 1 } else { 0 };
            let end = front.seq.wrapping_add(front.data.len() as u32).wrapping_add(fin);
            if seq::leq(end, una) {
                self.segs.pop_front();
                acked += 1;
            } else {
                break;
            }
        }
        if acked > 0 {
            self.timer_ms = if self.segs.is_empty() { None } else { Some(now) };
        }
        acked
    }
}
