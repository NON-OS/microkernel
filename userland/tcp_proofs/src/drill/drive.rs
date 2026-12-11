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
//! The wire side of a run: the clock moved to the time of a step with the
//! the timers of the capsule run, the segments of the peer fed in (its sequence numbers
//! counted from 0, the stack from the first it sent), and the stack
//! segments taken in order and held to the ones the script expects.

use std::collections::VecDeque;
use std::string::String;
use std::vec::Vec;

use super::calls::PORT;
use super::compare::{compare, Met};
use super::pkt::{self, Pkt};
use crate::peer::{drain, inject, sent, Seg, PEER_ISS, PEER_PORT};

const START_MS: i64 = 1_000_000;

pub struct Run {
    pub queue: VecDeque<Seg>,
    pub local: Option<(u32, u16)>,
    pub diffs: Vec<String>,
}

impl Run {
    pub fn advance(&mut self, t: f64) {
        nonos_libc::set_time(START_MS + (t * 1000.0).round() as i64);
        crate::server::tick::tick();
        self.queue.extend(sent());
    }

    pub fn feed(&mut self, p: &Pkt, line: usize) -> Result<(), String> {
        let (isn, port) = self.local.unwrap_or((0, PORT));
        let ack = match p.ack {
            Some(a) if self.local.is_some() => isn.wrapping_add(a),
            Some(_) => return Err(format!("line {line}: an ack before the stack's first segment")),
            None => 0,
        };
        let mut s = Seg::from_peer(port, PEER_ISS.wrapping_add(p.start), ack, p.flags, &vec![0u8; p.len as usize]);
        s.sport = PEER_PORT;
        s.window = p.win.unwrap_or(65535);
        s.options = p.opts.as_deref().map(pkt::encode).unwrap_or_default();
        inject(s);
        drain();
        Ok(())
    }

    pub fn expect(&mut self, p: &Pkt, line: usize) -> Result<(), String> {
        let got = self.queue.pop_front().ok_or(format!("line {line}: nothing was sent"))?;
        let (got, parts) = self.coalesce(got, p.len);
        if parts > 1 {
            self.diffs.push(format!("line {line}: sent as {parts} segments where the script's one is a TSO segment"));
        }
        if self.local.is_none() && got.flags & crate::peer::SYN != 0 {
            self.local = Some((got.seq.wrapping_sub(p.start), got.sport));
        }
        // Before any SYN of its own (a reset refusing the SYN of the peer) the
        // the numbers of the stack are its own, counted from 0.
        let isn = self.local.map_or(0, |(isn, _)| isn);
        match compare(p, &got, isn, PEER_ISS) {
            Ok(Met::Exact) => Ok(()),
            Ok(Met::Core(d)) => {
                self.diffs.extend(d.into_iter().map(|d| format!("line {line}: {d}")));
                Ok(())
            }
            Err(e) => Err(format!("line {line}: {e}")),
        }
    }

    /// `got` and the segments queued right behind it that continue it, up
    /// to `want` bytes: the scripts are recorded on Linux with TSO, which
    /// hands its NIC one segment of several MSS that this stack sends as
    /// several. A continuation has the next sequence number, the same ack
    /// and the same flags but PSH, which only the last carries.
    fn coalesce(&mut self, mut got: Seg, want: u32) -> (Seg, usize) {
        let mut parts = 1;
        while (got.payload.len() as u32) < want {
            let Some(next) = self.queue.front() else { break };
            let at = got.seq.wrapping_add(got.payload.len() as u32);
            let psh = crate::peer::PSH;
            if next.seq != at || next.ack != got.ack || (next.flags | psh) != (got.flags | psh) {
                break;
            }
            let Some(next) = self.queue.pop_front() else { break };
            got.payload.extend_from_slice(&next.payload);
            got.flags = next.flags;
            parts += 1;
        }
        (got, parts)
    }
}

