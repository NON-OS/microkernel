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
//! What a tunnelled stream shows its caller, from what it holds: the rules
//! Opening a tunnel for a stream connect made off Direct. The host goes to
//! the proxy by name or as the address written out, so the exit resolves
//! or reaches it and this machine never looks it up. The opening is stepped
//! by the serve loop (pump.rs), never waited on here.

extern crate alloc;

use alloc::string::String;
use alloc::vec::Vec;
use core::fmt::Write;

use nonos_libc::{mk_debug, mk_time_millis};
use nonos_route_link::{for_host, Route, RouteOpening};

use super::rules::{free_stream, Phase};
use super::table::{Entry, Link, Owed, TUNNELS};
use crate::protocol::{E_NO_TRANSPORT, E_OK, E_TABLE_FULL};
use crate::sockets::SocketKey;

/// The most one call to a proxy waits while the serve loop steps it.
pub const SLICE_MS: u64 = 2;

const DOWN: &[u8] = b"[SOCKETS] tunnel refused: the chosen network is not running\n";
const NO_STREAM: &[u8] = b"[SOCKETS] tunnel refused: every proxy stream is in use\n";

/// Begin a tunnel for `key` to `host` (a name, or `ip` written out when
/// empty) on `port`, through the network `route` names. `owed` is the
/// blocking connect to answer once it opens; None answers nothing later.
/// E_OK when the opening is under way; otherwise nothing was begun.
pub fn begin(
    key: SocketKey,
    route: Route,
    host: &[u8],
    ip: [u8; 4],
    port: u16,
    owed: Option<Owed>,
) -> u16 {
    let name = match core::str::from_utf8(host) {
        Ok(h) if !h.is_empty() => String::from(h),
        _ => dotted(ip),
    };
    let route = for_host(route, &name, anon_port(route));
    let mut list = TUNNELS.lock();
    let Some(stream) = free_stream(list.iter().map(|e| e.stream)) else {
        mk_debug(NO_STREAM.as_ptr(), NO_STREAM.len());
        return E_TABLE_FULL;
    };
    let Ok(opening) = RouteOpening::begin_on(route, &name, port, SLICE_MS, stream) else {
        mk_debug(DOWN.as_ptr(), DOWN.len());
        return E_NO_TRANSPORT;
    };
    list.retain(|e| e.key != key);
    list.push(Entry {
        key,
        stream,
        link: Link::Opening(opening),
        phase: Phase::Opening,
        owed,
        inbound: Vec::new(),
        outbound: Vec::new(),
        next_ask_ms: mk_time_millis(),
        told: 0,
        held: Vec::new(),
    });
    E_OK
}

/// the port of net.anon when `route` goes through it, for a .onion host; a .onion
/// host on any other route finds none and is refused (`for_host`).
fn anon_port(route: Route) -> u32 {
    match route {
        Route::Anon(p) => p,
        _ => nonos_socket::lookup(b"net.anon"),
    }
}

fn dotted(ip: [u8; 4]) -> String {
    let mut s = String::new();
    let _ = write!(s, "{}.{}.{}.{}", ip[0], ip[1], ip[2], ip[3]);
    s
}
