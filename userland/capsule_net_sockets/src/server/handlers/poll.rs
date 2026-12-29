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

//! POLL: one byte of readiness (bit0 readable, bit1 writable, bit2 finished)
//! without draining; a shut read half or held bytes read as readable.

use crate::clients::{tcp, udp};
use crate::protocol::{E_NOT_CONNECTED, E_NO_HANDLE, E_NO_TRANSPORT, E_OK, OP_POLL};
use crate::server::handlers::io::u32_at;
use crate::server::parse_req::Request;
use crate::server::respond::respond;
use crate::sockets::{Kind, Socket, SocketKey, SOCKETS};
use crate::state;

// Report one socket readiness without draining it: the transport
// non-consuming poll gives bit0 (a recv would return data), bit1 (a send
// would accept data) and, for a stream, bit2 (the peer has finished and
// nothing is left to read). A listening stream is readable while a
// connection waits for its ACCEPT. The reply is a single byte, so a reactor
// can poll a whole wait-set cheaply.
pub fn handle(pid: u32, req: &Request, body: &[u8], tx: &mut [u8]) {
    let handle = match u32_at(body, 0) {
        Ok(handle) => handle,
        Err(e) => return status(pid, req, e, tx),
    };
    let key = SocketKey::of(pid, handle);
    let Some(sock) = SOCKETS.with(key, |s| *s) else {
        return status(pid, req, E_NO_HANDLE, tx);
    };
    // A shut read half reads as the end at once: readable, and finished.
    if super::shut::halves(key) & super::shut::READ != 0 {
        if tx.len() > 20 {
            tx[20] = 0x05;
            respond(pid, OP_POLL, E_OK, req.request_id, 1, tx);
        }
        return;
    }
    let held = super::held::len(key);
    // Held bytes are an answer even when the transport cannot give one.
    let polled = match poll_socket(sock) {
        Err(_) if held > 0 => Ok(0),
        polled => polled,
    };
    match polled.map(|bits| with_held(bits, held)) {
        Ok(bits) => {
            if tx.len() > 20 {
                tx[20] = bits;
                respond(pid, OP_POLL, E_OK, req.request_id, 1, tx);
            } else {
                status(pid, req, E_NO_TRANSPORT, tx);
            }
        }
        Err(e) => status(pid, req, e, tx),
    }
}

fn poll_socket(sock: Socket) -> Result<u8, u16> {
    match sock.kind {
        Kind::Stream if sock.tunnel || sock.looped => Ok(sock.tunnel_level),
        Kind::Stream if sock.transport_handle != 0 => {
            tcp::poll(state::tcp(), sock.transport_handle).map_err(|_| E_NO_TRANSPORT)
        }
        // A datagram socket is ready by its bound port, as RECV reads it;
        // unbound, it has nothing to wait on, as RECV says the same.
        // A loopback datagram held here is readable too.
        Kind::Datagram => match sock.local {
            Some(local) => {
                let held = u8::from(crate::loopback::dgram::waiting(sock.key));
                // Bound here alone: writable, and readable by what is held.
                if sock.here_only {
                    return Ok(0x02 | held);
                }
                udp::poll(state::udp(), local.port).map(|b| b | held).or(match held {
                    0 => Err(E_NO_TRANSPORT),
                    _ => Ok(0x03),
                })
            }
            None => Err(E_NOT_CONNECTED),
        },
        _ => Err(E_NOT_CONNECTED),
    }
}

/// Bytes a peek holds are readable, and a stream with bytes held is not yet
/// finished, whatever its transport says.
fn with_held(bits: u8, held: usize) -> u8 {
    if held == 0 {
        bits
    } else {
        (bits | 0x01) & !0x04
    }
}

fn status(pid: u32, req: &Request, errno: u16, tx: &mut [u8]) {
    respond(pid, OP_POLL, errno, req.request_id, 0, tx);
}
