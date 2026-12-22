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
//! How a connect leaves, decided before anything is sent. A stream or
//! A stream connect off Direct: a tunnel is begun for the socket and the
//! socket marked as carried by it. A blocking connect is answered when the
//! tunnel opens or fails (tunnel/settle.rs); a non-blocking one is answered
//! now and learns the tunnel opened by its socket becoming writable.

use nonos_route_link::Route;

use crate::protocol::{E_NO_HANDLE, E_OK};
use crate::server::parse_req::Request;
use crate::server::request::current;
use crate::server::respond::respond;
use crate::sockets::{RemoteAddr4, SocketKey, SOCKETS};
use crate::tunnel::{self, Owed};

/// Where a tunnel goes: `host` (a name, or `ip` written out when empty) on
/// `port`.
pub struct Target<'a> {
    pub host: &'a [u8],
    pub ip: [u8; 4],
    pub port: u16,
}

/// Begin `key` tunnel to `to`, answering `op` now or once it settles as
/// `blocking` says.
pub fn tunnel_connect(
    pid: u32,
    op: u16,
    req: &Request,
    key: SocketKey,
    to: Target<'_>,
    blocking: bool,
    tx: &mut [u8],
) {
    let Target { host, ip, port } = to;
    let owed = blocking.then(|| Owed { ipc: current(), op, request_id: req.request_id });
    // The network the grant of the caller names, or the default (app_route).
    let route = Route::for_choice(super::super::app_route::chosen_for(pid));
    let mut errno = tunnel::begin(key, route, host, ip, port, owed);
    if errno == E_OK {
        let marked = SOCKETS.with(key, |s| {
            s.remote = Some(RemoteAddr4 { ip, port });
            s.tunnel = true;
        });
        if marked.is_none() {
            tunnel::close(key);
            errno = E_NO_HANDLE;
        } else if blocking {
            return;
        }
    }
    respond(pid, op, errno, req.request_id, 0, tx);
}
