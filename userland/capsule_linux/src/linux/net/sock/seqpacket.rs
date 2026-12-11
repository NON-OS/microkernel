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

//! Whole records sent between the two ends of a Unix socket pair.

use crate::linux::abi::errno::{EAGAIN, EBADF, EMSGSIZE, EPIPE};

use super::gram_room::cost;
use super::name::{Gram, Peer};
use super::table::Socks;
use super::types::{Domain, Proto, Sock};

/// Whether the receive queue can hold a record with this many payload bytes.
pub(super) fn room(peer: &Sock, len: usize) -> bool {
    let used = peer.grams.iter().fold(0usize, |n, g| n.saturating_add(cost(g.bytes.len())));
    cost(len) <= (peer.opts.rcvbuf as usize).saturating_sub(used)
}

impl Socks {
    /// Queue the whole record, or return an error without queuing any of it.
    pub fn send_packet(&mut self, id: u32, bytes: &[u8]) -> Result<usize, i64> {
        let s = self.get(id).ok_or(EBADF)?;
        if s.proto != Proto::SeqPacket || s.domain != Domain::Unix || s.wr_shut || !s.connected {
            return Err(EPIPE);
        }
        let peer = self.get_mut(s.peer.ok_or(EPIPE)?).ok_or(EPIPE)?;
        if peer.proto != Proto::SeqPacket || peer.domain != Domain::Unix || peer.rd_shut {
            return Err(EPIPE);
        }
        if cost(bytes.len()) > peer.opts.rcvbuf as usize {
            return Err(EMSGSIZE);
        }
        if !room(peer, bytes.len()) {
            return Err(EAGAIN);
        }
        peer.grams.push_back(Gram { from: Peer::Unix(None), bytes: bytes.to_vec() });
        Ok(bytes.len())
    }
}
