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

//! RECV: a numbered read may be replayed; a shut read half is the end; bytes a
//! peek held come first, then the transport of the socket is read.

use crate::clients::{tcp, udp};
use crate::protocol::{E_NOT_CONNECTED, E_NO_HANDLE, E_NO_TRANSPORT, E_OK, E_RX_EMPTY, OP_RECV};
use crate::server::handlers::held;
use crate::server::handlers::io::u32_at;
use crate::server::handlers::mixnet_recv::recv_mixnet;
use crate::server::handlers::recv_cap::recv_cap;
use crate::server::handlers::recv_replay;
use crate::server::parse_req::Request;
use crate::server::respond::respond;
use crate::sockets::{Kind, Socket, SocketKey, SOCKETS};
use crate::state;

pub fn handle(pid: u32, req: &Request, body: &[u8], tx: &mut [u8]) {
    let handle = match u32_at(body, 0) {
        Ok(handle) => handle,
        Err(e) => return status(pid, req, e, tx),
    };
    /* A reader that numbers its reads sends the number after the handle. */
    let seq = u32_at(body, 4).ok();
    let out = 20..20 + recv_cap(body);
    let key = SocketKey::of(pid, handle);
    let Some(sock) = SOCKETS.with(key, |s| *s) else {
        return status(pid, req, E_NO_HANDLE, tx);
    };
    match seq.map(|seq| recv_replay::again(key, seq, &mut tx[out.clone()])) {
        Some(Ok(Some(n))) => {
            respond(pid, OP_RECV, E_OK, req.request_id, n as u32, tx);
            return;
        }
        Some(Err(e)) => return status(pid, req, e, tx),
        _ => {}
    }
    // A shut read half is the end of the stream, whatever is still coming.
    if super::shut::halves(key) & super::shut::READ != 0 {
        respond(pid, OP_RECV, E_OK, req.request_id, 0, tx);
        return;
    }
    // What a peek took off the transport is the front of what is read.
    let datagram = sock.kind == Kind::Datagram;
    let got = match held::take(key, &mut tx[out.clone()], datagram) {
        Some(n) => Ok(n),
        None => recv_socket(sock, &mut tx[out]),
    };
    match got {
        Ok(n) => {
            if let Some(seq) = seq.filter(|_| n > 0) {
                recv_replay::keep(key, seq, &tx[20..20 + n]);
            }
            respond(pid, OP_RECV, E_OK, req.request_id, n as u32, tx);
        }
        Err(e) => {
            // Nothing to read now: the next byte is news to a watcher.
            if e == E_NO_TRANSPORT {
                crate::watch::rearm_after(key, crate::watch::table::READ);
            }
            status(pid, req, e, tx)
        }
    }
}

pub(super) fn recv_socket(sock: Socket, out: &mut [u8]) -> Result<usize, u16> {
    match sock.kind {
        // An empty queue on an open stream is E_RX_EMPTY; the end of the
        // stream is E_OK with no bytes.
        Kind::Stream if sock.tunnel => crate::tunnel::recv(sock.key, out),
        Kind::Stream if sock.looped => crate::loopback::stream::recv(sock.key, out),
        Kind::Stream if sock.transport_handle != 0 => {
            match tcp::read(state::tcp(), sock.transport_handle, out) {
                Ok(tcp::Read::Bytes(n)) => Ok(n),
                Ok(tcp::Read::End) => Ok(0),
                Ok(tcp::Read::Nothing) => Err(E_RX_EMPTY),
                Err(_) => Err(E_NO_TRANSPORT),
            }
        }
        Kind::Datagram => {
            let Some(local) = sock.local else { return Err(E_NOT_CONNECTED) };
            if let Some(n) = crate::loopback::dgram::take(sock.key, out) {
                return Ok(n);
            }
            // Bound here alone: what loopback holds is all there is.
            if sock.here_only {
                return Err(E_NO_TRANSPORT);
            }
            udp::recv(state::udp(), local.port, out).map_err(|_| E_NO_TRANSPORT)
        }
        Kind::Mixnet if sock.transport_handle != 0 => recv_mixnet(sock, out),
        _ => Err(E_NOT_CONNECTED),
    }
}

fn status(pid: u32, req: &Request, errno: u16, tx: &mut [u8]) {
    respond(pid, OP_RECV, errno, req.request_id, 0, tx);
}
