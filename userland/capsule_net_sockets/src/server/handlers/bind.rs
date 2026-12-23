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

//! BIND: port 0 picks an ephemeral port; a stream port already bound by any
//! socket is refused; a datagram port is bound at net.udp too, and net.udp
//! refusing the route is relayed as E_ROUTE_REFUSED, never as a port in use.

use super::ephemeral::{pick, Try};
use crate::clients::{udp, Failed};
use crate::protocol::{
    E_ALREADY_BOUND, E_BAD_ADDR, E_NO_HANDLE, E_NO_TRANSPORT, E_OK, E_ROUTE_REFUSED, OP_BIND,
};
use crate::server::handlers::io::{ip4_at, u16_at, u32_at};
use crate::server::parse_req::Request;
use crate::server::respond::respond;
use crate::sockets::{Kind, LocalAddr4, SocketKey, SOCKETS};
use crate::state;

pub fn handle(pid: u32, req: &Request, body: &[u8], tx: &mut [u8]) {
    let (handle, port) = match parse_body(body) {
        Ok(v) => v,
        Err(e) => return status(pid, req, e, tx),
    };
    let key = SocketKey::of(pid, handle);
    let Some(sock) = SOCKETS.with(key, |s| *s) else {
        return status(pid, req, E_NO_HANDLE, tx);
    };
    if sock.bound {
        return status(pid, req, E_ALREADY_BOUND, tx);
    }
    let port = match (sock.kind, port) {
        // Any free port, for a datagram socket that asked for none.
        (Kind::Datagram, 0) => match pick(|p| datagram_try(udp::bind(state::udp(), p))) {
            Ok(Some(p)) => p,
            Ok(None) => return status(pid, req, E_NO_TRANSPORT, tx),
            Err(e) => return status(pid, req, e, tx),
        },
        // A stream port is this service to give: one no bound stream
        // socket holds, never one still held.
        (Kind::Stream, 0) => match pick(stream_try) {
            Ok(Some(p)) => p,
            Ok(None) | Err(_) => return status(pid, req, E_NO_TRANSPORT, tx),
        },
        (Kind::Stream, p) if stream_port_held(p) => return status(pid, req, E_NO_TRANSPORT, tx),
        (_, 0) => return status(pid, req, E_BAD_ADDR, tx),
        (Kind::Datagram, p) => match datagram_try(udp::bind(state::udp(), p)) {
            Try::Taken => p,
            Try::PassedOver => return status(pid, req, E_NO_TRANSPORT, tx),
            Try::Refused(e) => return status(pid, req, e, tx),
        },
        (_, p) => p,
    };
    let updated = SOCKETS.with(key, |s| {
        s.local = Some(LocalAddr4 { port });
        s.bound = true;
    });
    if updated.is_none() && sock.kind == Kind::Datagram {
        let _ = udp::unbind(state::udp(), port);
    }
    status(pid, req, updated.map_or(E_NO_HANDLE, |_| E_OK), tx);
}

/// Whether a bound stream socket, of any process, holds `port`.
pub fn stream_port_held(port: u16) -> bool {
    SOCKETS
        .first(|s| s.kind == Kind::Stream && s.bound && s.local.is_some_and(|l| l.port == port))
        .is_some()
}

/// A net.udp BIND as a try: its route refusal holds for every port, while
/// a port held, a full table or a net.udp that did not answer may not.
pub fn datagram_try(bound: Result<(), Failed>) -> Try {
    match bound {
        Ok(()) => Try::Taken,
        Err(Failed::Status(udp::E_REFUSED)) => Try::Refused(E_ROUTE_REFUSED),
        Err(Failed::Status(_) | Failed::Unanswered) => Try::PassedOver,
    }
}

fn stream_try(port: u16) -> Try {
    if stream_port_held(port) {
        Try::PassedOver
    } else {
        Try::Taken
    }
}

fn parse_body(body: &[u8]) -> Result<(u32, u16), u16> {
    let handle = u32_at(body, 0)?;
    let _ = ip4_at(body, 4)?;
    Ok((handle, u16_at(body, 8)?))
}

fn status(pid: u32, req: &Request, errno: u16, tx: &mut [u8]) {
    respond(pid, OP_BIND, errno, req.request_id, 0, tx);
}
