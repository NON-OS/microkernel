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

//! `Cc`: Reno-style congestion window; slow start then additive increase, halving
//! on RTO to one MSS, fast retransmit and window inflation on duplicate ACKs,
//! and the NewReno recovery point that tells a partial ACK (RFC 6582).

use super::{seq, INIT_CWND, MSS};

pub struct Cc {
    cwnd: u32,
    ssthresh: u32,
    dupacks: u8,
    recover: Option<u32>,
}

impl Cc {
    pub const fn new() -> Self {
        Cc { cwnd: INIT_CWND, ssthresh: u32::MAX, dupacks: 0, recover: None }
    }
    pub fn cwnd(&self) -> u32 {
        self.cwnd
    }
    pub fn on_new_ack(&mut self) {
        self.dupacks = 0;
        let mss = MSS as u32;
        if self.cwnd < self.ssthresh {
            self.cwnd = self.cwnd.saturating_add(mss);
        } else {
            self.cwnd = self.cwnd.saturating_add((mss * mss / self.cwnd.max(1)).max(1));
        }
    }
    pub fn on_rto(&mut self) {
        let mss = MSS as u32;
        self.ssthresh = (self.cwnd / 2).max(2 * mss);
        self.cwnd = mss;
        self.dupacks = 0;
    }
    pub fn on_dup_ack(&mut self) -> bool {
        self.dupacks = self.dupacks.saturating_add(1);
        if self.dupacks == crate::tcp::DUP_ACK_THRESH {
            let mss = MSS as u32;
            self.ssthresh = (self.cwnd / 2).max(2 * mss);
            self.cwnd = self.ssthresh.saturating_add(3 * mss);
            true
        } else {
            if self.dupacks > crate::tcp::DUP_ACK_THRESH {
                self.cwnd = self.cwnd.saturating_add(MSS as u32);
            }
            false
        }
    }
    /// A loss found with `nxt` the next byte to send: recovery lasts until
    /// all of what was sent before it is acknowledged.
    pub fn enter_recovery(&mut self, nxt: u32) {
        self.recover = Some(nxt);
    }
    /// Whether an ACK of new data up to `ack` is partial: in recovery and
    /// short of its point, so the next hole is to be resent at once. The
    /// ACK that reaches the point ends recovery.
    pub fn partial(&mut self, ack: u32) -> bool {
        match self.recover {
            Some(point) if seq::lt(ack, point) => true,
            Some(_) => {
                self.recover = None;
                false
            }
            None => false,
        }
    }
}
