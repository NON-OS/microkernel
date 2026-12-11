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

//! UDP POLL: one bound the readiness of the port, answered as a single byte. The
//! port is found the way RECV finds it, by the caller and the port together,
//! so a caller learns nothing about a port it did not bind.

use smoltcp::socket::udp;

use super::poll_bits::udp_poll_bits;
use super::poll_body::poll_port;
use crate::protocol::udp::{E_NO_SOCKET, E_OK, MAGIC_NUDP, OP_POLL};
use crate::server::parse_req::Request;
use crate::server::respond::reply;
use crate::state;
use crate::udp_ports;

pub fn handle(sender_pid: u32, req: &Request, body: &[u8], tx: &mut [u8]) {
    let local_port = match poll_port(body) {
        Ok(port) => port,
        Err(errno) => {
            let _ = reply(sender_pid, MAGIC_NUDP, OP_POLL, errno, req.request_id, &[], tx);
            return;
        }
    };
    let Some(sock_handle) = udp_ports::get(sender_pid, local_port) else {
        let _ = reply(sender_pid, MAGIC_NUDP, OP_POLL, E_NO_SOCKET, req.request_id, &[], tx);
        return;
    };
    let bits = state::with_iface(|_iface, sockets, _dev| {
        udp_poll_bits(sockets.get::<udp::Socket>(sock_handle))
    });
    match bits {
        Some(b) => {
            let _ = reply(sender_pid, MAGIC_NUDP, OP_POLL, E_OK, req.request_id, &[b], tx);
        }
        // No interface yet: the port cannot have been bound, so it is the
        // same answer RECV gives a port it does not know.
        None => {
            let _ = reply(sender_pid, MAGIC_NUDP, OP_POLL, E_NO_SOCKET, req.request_id, &[], tx);
        }
    }
}
