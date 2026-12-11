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

//! Reading one stream socket, its reads numbered as the C library numbers
//! them: a read whose reply never came is asked again under the same number
//! and net.sockets hands back the same bytes (recv_replay.rs), so a figure
//! never loses bytes to one late reply.

use alloc::vec;
use alloc::vec::Vec;

use crate::sock::{call, CALL_MS, HDR, NO_REPLY, OP_RECV, RECV_MAX, RX_EMPTY};

pub struct Reader {
    port: u32,
    handle: u32,
    seq: u32,
    rx: Vec<u8>,
}

impl Reader {
    pub fn new(port: u32, handle: u32) -> Reader {
        Reader { port, handle, seq: 0, rx: vec![0u8; HDR + RECV_MAX] }
    }

    /// Up to `want` bytes, at most RECV_MAX: the count read, 0 at the end
    /// of the stream, Err(RX_EMPTY) while nothing has arrived.
    pub fn read(&mut self, want: usize) -> Result<usize, u16> {
        let seq = self.seq.wrapping_add(1);
        let mut body = [0u8; 12];
        body[0..4].copy_from_slice(&self.handle.to_le_bytes());
        body[4..8].copy_from_slice(&seq.to_le_bytes());
        body[8..12].copy_from_slice(&(want.clamp(1, RECV_MAX) as u32).to_le_bytes());
        let got = call(self.port, OP_RECV, &body, &mut self.rx, CALL_MS);
        // A read with no reply keeps its number, so the next one asks again.
        if got != Err(NO_REPLY) {
            self.seq = seq;
        }
        got
    }

    /// Read until `want` bytes have come, waiting through empty queues: the
    /// bytes read, fewer only at the end of the stream; an error otherwise,
    /// RX_EMPTY among them once a peer has sent nothing for STALL waits.
    pub fn read_exact(&mut self, want: usize) -> Result<usize, u16> {
        let (mut have, mut idle) = (0, 0u32);
        while have < want {
            match self.read(want - have) {
                Ok(0) => break,
                Ok(n) => (have, idle) = (have + n, 0),
                Err(RX_EMPTY) | Err(NO_REPLY) if idle < STALL => {
                    idle += 1;
                    let _ = nonos_libc::mk_yield();
                }
                Err(e) => return Err(e),
            }
        }
        Ok(have)
    }
}

/// Empty reads in a row before a stream is taken as stalled: some seconds of
/// yields, far past any queue a figure here leaves unread.
const STALL: u32 = 1_000_000;
