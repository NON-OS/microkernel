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
//! socket is refused. A datagram socket bound to 127.0.0.0/8 is bound here
//! alone, on a port of its own run (loopback/dgram_rule.rs); any other is
//! bound at net.udp too, and net.udp refusing the route is relayed as
//! E_ROUTE_REFUSED, never as a port in use, but for a bind to any address,
//! which is then bound here alone and keeps loopback.

use super::ephemeral::{pick, Try};
use crate::clients::{udp, Failed};
use crate::loopback::dgram_rule::{bind_at, here_when_refused, BindAt};
use crate::protocol::{
    E_ALREADY_BOUND, E_BAD_ADDR, E_NO_HANDLE, E_NO_TRANSPORT, E_OK, E_ROUTE_REFUSED, OP_BIND,
};
use crate::server::handlers::io::{ip4_at, u16_at, u32_at};
use crate::server::parse_req::Request;
use crate::server::respond::respond;
use crate::sockets::{Kind, LocalAddr4, SocketKey, SOCKETS};
use crate::state;

pub fn handle(pid: u32, req: &Request, body: &[u8], tx: &mut [u8]) {
    let (handle, ip, port) = match parse_body(body) {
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
    let here = |p| here_port(key.pid, p).map(|p| (p, true)).ok_or(E_NO_TRANSPORT);
    let taken = match (sock.kind, port) {
        // To loopback: here alone, on a port of this run.
        (Kind::Datagram, p) if bind_at(ip) == BindAt::Here => here(p),
        // Any free port, for a datagram socket that asked for none.
        (Kind::Datagram, 0) => match pick(|p| match here_port(key.pid, p) {
            Some(_) => datagram_try(udp::bind(state::udp(), p)),
            None => Try::PassedOver,
        }) {
            Ok(Some(p)) => Ok((p, false)),
            Ok(None) => Err(E_NO_TRANSPORT),
            Err(E_ROUTE_REFUSED) if here_when_refused(ip) => here(0),
            Err(e) => Err(e),
        },
        // A stream port is this service to give: one no bound stream
        // socket holds, never one still held.
        (Kind::Stream, 0) => match pick(stream_try) {
            Ok(Some(p)) => Ok((p, false)),
            Ok(None) | Err(_) => Err(E_NO_TRANSPORT),
        },
        (Kind::Stream, p) if stream_port_held(p) => Err(E_NO_TRANSPORT),
        (_, 0) => Err(E_BAD_ADDR),
        // A port this run holds here is held for net.udp too.
        (Kind::Datagram, p) if here_port(key.pid, p).is_none() => Err(E_NO_TRANSPORT),
        (Kind::Datagram, p) => match datagram_try(udp::bind(state::udp(), p)) {
            Try::Taken => Ok((p, false)),
            Try::PassedOver => Err(E_NO_TRANSPORT),
            Try::Refused(E_ROUTE_REFUSED) if here_when_refused(ip) => here(p),
            Try::Refused(e) => Err(e),
        },
        (_, p) => Ok((p, false)),
    };
    let (port, here_only) = match taken {
        Ok(v) => v,
        Err(e) => return status(pid, req, e, tx),
    };
    let updated = SOCKETS.with(key, |s| {
        s.local = Some(LocalAddr4 { port });
        s.bound = true;
        s.here_only = here_only;
    });
    if updated.is_none() && sock.kind == Kind::Datagram && !here_only {
        let _ = udp::unbind(state::udp(), port);
    }
    status(pid, req, updated.map_or(E_NO_HANDLE, |_| E_OK), tx);
}

/// A port for a datagram socket of the run `owner` bound here alone: `port`
/// when no datagram socket of that run holds it, else None; for port 0, the
/// first free one of the dynamic range. Another run holding it is no matter.
pub fn here_port(owner: u32, port: u16) -> Option<u16> {
    let held = |p| crate::loopback::dgram::bound_to(owner, p).is_some();
    match port {
        0 => pick(|p| if held(p) { Try::PassedOver } else { Try::Taken }).ok().flatten(),
        p if held(p) => None,
        p => Some(p),
    }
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

fn parse_body(body: &[u8]) -> Result<(u32, [u8; 4], u16), u16> {
    Ok((u32_at(body, 0)?, ip4_at(body, 4)?, u16_at(body, 8)?))
}

fn status(pid: u32, req: &Request, errno: u16, tx: &mut [u8]) {
    respond(pid, OP_BIND, errno, req.request_id, 0, tx);
}
