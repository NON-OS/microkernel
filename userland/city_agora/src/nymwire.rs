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
//! The net.nym IPC wire, as a city speaks it: the 20-byte request header,
//! a reply errno and body, and the records of a batched read put back
//! into whole messages (capsule_net_nym `server/parse_req.rs`,
//! `respond.rs`, `protocol/batch.rs`).

use alloc::vec::Vec;

pub const HDR_LEN: usize = 20;
pub const MAGIC: u32 = 0x4E59_4D31;
pub const OP_OPEN_SESSION: u16 = 3;
pub const OP_SEND: u16 = 4;
pub const OP_SET_DESTINATION: u16 = 17;
pub const OP_RECV_BATCH: u16 = 20;
pub const OP_ADDRESS: u16 = 22;
/// Take the mail other clients seal to the address of this client.
pub const OP_LISTEN_INBOX: u16 = 23;
/// A batch record continues a message, or the message goes on in the next.
pub const FLAG_CONT: u8 = 1;
pub const FLAG_MORE: u8 = 2;
/// The longest message a city puts back together: an Agora frame is far
/// shorter, so anything longer is not one.
pub const JOIN_MAX: usize = 64 * 1024;

pub fn request(op: u16, request_id: u32, body: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(HDR_LEN + body.len());
    out.extend_from_slice(&MAGIC.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&op.to_le_bytes());
    out.extend_from_slice(&[0, 0, 0, 0]);
    out.extend_from_slice(&request_id.to_le_bytes());
    out.extend_from_slice(&(body.len() as u32).to_le_bytes());
    out.extend_from_slice(body);
    out
}

/// A reply errno and body, or None when it is short or that of not net.nym.
pub fn reply(buf: &[u8]) -> Option<(u16, &[u8])> {
    let head = buf.get(..HDR_LEN)?;
    if u32::from_le_bytes([head[0], head[1], head[2], head[3]]) != MAGIC {
        return None;
    }
    let errno = u16::from_le_bytes([head[8], head[9]]);
    let len = u32::from_le_bytes([head[16], head[17], head[18], head[19]]) as usize;
    Some((errno, buf.get(HDR_LEN..HDR_LEN.checked_add(len)?)?))
}

/// Whole messages put back together from batched reads, a part-built one
/// carried from one read to the next.
#[derive(Default)]
pub struct Joiner {
    partial: Vec<u8>,
    open: bool,
}

impl Joiner {
    pub fn new() -> Joiner {
        Joiner::default()
    }

    /// The messages a batch completes. A continuation with nothing begun,
    /// or a message past JOIN_MAX, is dropped; a record that does not fit
    /// ends the batch.
    pub fn take(&mut self, mut batch: &[u8]) -> Vec<Vec<u8>> {
        let mut done = Vec::new();
        while batch.len() >= 5 {
            let flags = batch[0];
            let len = u32::from_le_bytes([batch[1], batch[2], batch[3], batch[4]]) as usize;
            let Some(bytes) = batch.get(5..5 + len) else { break };
            batch = &batch[5 + len..];
            if flags & FLAG_CONT == 0 {
                self.partial.clear();
                self.open = true;
            }
            if !self.open || self.partial.len() + bytes.len() > JOIN_MAX {
                self.open = false;
                continue;
            }
            self.partial.extend_from_slice(bytes);
            if flags & FLAG_MORE == 0 {
                done.push(core::mem::take(&mut self.partial));
                self.open = false;
            }
        }
        done
    }
}
