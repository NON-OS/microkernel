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

//! SEND: a shut write half refuses; loopback and tunnel streams may hold the
//! reply; a datagram to a loopback address is delivered here to a socket of
//! the same run, never sent, and one from a socket bound here alone to any
//! other address is refused.

use crate::clients::udp;
use crate::loopback::dgram_rule::{send_way, SendWay};
use crate::protocol::{E_BAD_ADDR, E_NOT_CONNECTED, E_NO_HANDLE, E_NO_TRANSPORT, E_OK, OP_SEND};
use crate::server::handlers::io::u32_at;
use crate::server::handlers::mixnet_send::send_mixnet;
use crate::server::parse_req::Request;
use crate::server::request::current;
use crate::server::respond::respond;
use crate::sockets::{Kind, Socket, SocketKey, SOCKETS};
use crate::state;
use crate::tunnel::Owed;

pub fn handle(pid: u32, req: &Request, body: &[u8], tx: &mut [u8]) {
    if body.len() < 4 {
        return status(pid, req, crate::protocol::E_BAD_LEN, tx);
    }
    let handle = match u32_at(body, 0) {
        Ok(handle) => handle,
        Err(e) => return status(pid, req, e, tx),
    };
    let key = SocketKey::of(pid, handle);
    let Some(sock) = SOCKETS.with(key, |s| *s) else {
        return status(pid, req, E_NO_HANDLE, tx);
    };
    // A shut write half takes nothing more: a connection gone, to a sender.
    if super::shut::halves(key) & super::shut::WRITE != 0 {
        return status(pid, req, E_NO_TRANSPORT, tx);
    }
    // A loopback stream with no room at its peer holds the send likewise.
    if sock.kind == Kind::Stream && sock.looped {
        let ipc = current();
        let owed = crate::loopback::stream::Owed { ipc, op: OP_SEND, request_id: req.request_id };
        match crate::loopback::stream::send(key, &body[4..], owed) {
            Some(errno) => return status(pid, req, errno, tx),
            None => return,
        }
    }
    // A tunnel with no room yet holds the send and answers it later.
    if sock.kind == Kind::Stream && sock.tunnel {
        let owed = Owed { ipc: current(), op: OP_SEND, request_id: req.request_id };
        match crate::tunnel::send(key, &body[4..], owed) {
            Some(errno) => return status(pid, req, errno, tx),
            None => return,
        }
    }
    // A stream net.tcp has no room for is held, never waited for here.
    if sock.kind == Kind::Stream && sock.transport_handle != 0 {
        let owed = super::send_held::Owed { ipc: current(), request_id: req.request_id };
        match super::send_held::send(key, sock.transport_handle, &body[4..], owed) {
            Some(errno) => return status(pid, req, errno, tx),
            None => return crate::watch::rearm_after(key, crate::watch::table::WRITE),
        }
    }
    let errno = send_socket(sock, &body[4..]);
    if errno != E_OK {
        // Not taken now: room to send is news to a watcher.
        crate::watch::rearm_after(key, crate::watch::table::WRITE);
    }
    status(pid, req, errno, tx);
}

fn send_socket(sock: Socket, payload: &[u8]) -> u16 {
    match sock.kind {
        Kind::Datagram => match (sock.local, sock.remote) {
            (Some(l), Some(r)) => match send_way(sock.here_only, r.ip) {
                // To this machine: queued here for a socket of this run,
                // never a frame (loopback/). A datagram none takes is
                // dropped, as UDP drops it, and answered the same.
                SendWay::Here => {
                    crate::loopback::dgram::deliver(sock.key.pid, l.port, r.port, payload);
                    E_OK
                }
                SendWay::NetUdp => udp::send(state::udp(), l.port, r.ip, r.port, payload)
                    .map(|_| E_OK)
                    .map_or(E_NO_TRANSPORT, |errno| errno),
                SendWay::Refused => E_BAD_ADDR,
            },
            _ => E_NOT_CONNECTED,
        },
        Kind::Mixnet if sock.transport_handle != 0 => match sock.remote {
            Some(r) => send_mixnet(sock.transport_handle, r.ip, r.port, payload),
            None => E_NOT_CONNECTED,
        },
        _ => E_NOT_CONNECTED,
    }
}

fn status(pid: u32, req: &Request, errno: u16, tx: &mut [u8]) {
    respond(pid, OP_SEND, errno, req.request_id, 0, tx);
}
