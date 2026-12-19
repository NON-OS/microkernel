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

//! CONNECT_HOST and CONNECT_HOST_NB: the route is asked before any lookup; off
//! Direct a stream goes to the tunnel by name and net.dns is never asked.

use nonos_libc::slice::bytes::debug_line;

use crate::protocol::{
    E_BAD_LEN, E_NAME_REFUSED, E_NO_HANDLE, OP_CONNECT_HOST, OP_CONNECT_HOST_NB,
};
use crate::server::parse_req::Request;
use crate::sockets::{Kind, SocketKey, SOCKETS};
use crate::{clients::dns, state};

use super::super::addr_route::Way;
use super::super::route_chosen::{connect_way, direct_chosen};
use super::host_target::host_target;
use super::parse_ipv4::parse_ipv4;
use super::tunnel_connect::{tunnel_connect, Target};
use super::{finish_host, parse_host, status_host};

/* Said once per refusal, without the name, which the log does not keep. */
const NAME_REFUSED: &[u8] = b"[SOCKETS] connect by name refused: the socket is a mixnet one \
or the chosen network is not Direct, and the name would be resolved in the clear\n";

/// CONNECT_HOST: the reply waits for the stream to be up.
pub fn handle_host(pid: u32, req: &Request, body: &[u8], tx: &mut [u8]) {
    connect_host(pid, OP_CONNECT_HOST, req, body, tx);
}

/// CONNECT_HOST_NB: the reply comes once the connect has started.
pub fn handle_host_nb(pid: u32, req: &Request, body: &[u8], tx: &mut [u8]) {
    connect_host(pid, OP_CONNECT_HOST_NB, req, body, tx);
}

fn connect_host(pid: u32, op: u16, req: &Request, body: &[u8], tx: &mut [u8]) {
    let (handle, port, host) = match parse_host::parse(body) {
        Some(v) => v,
        None => return status_host::status(pid, op, req, E_BAD_LEN, tx),
    };
    let key = SocketKey::of(pid, handle);
    let Some(kind) = SOCKETS.with(key, |s| s.kind) else {
        return status_host::status(pid, op, req, E_NO_HANDLE, tx);
    };
    // Off Direct a stream goes through the tunnel by name, so the exit
    // resolves it and net.dns is never asked.
    match connect_way(pid, kind == Kind::Mixnet, kind == Kind::Stream, parse_ipv4(host), port) {
        Way::Tunnel => {
            let ip = parse_ipv4(host).unwrap_or([0; 4]);
            let blocking = op == OP_CONNECT_HOST;
            return tunnel_connect(pid, op, req, key, Target { host, ip, port }, blocking, tx);
        }
        Way::Refused(errno) => return status_host::status(pid, op, req, errno, tx),
        Way::Loopback if kind == Kind::Stream => {
            return super::loop_connect::loop_connect(pid, op, req, key, port, tx)
        }
        Way::Direct | Way::Loopback => {}
    }
    let resolve = |name: &[u8]| dns::resolve_a(state::dns(), name);
    match host_target(kind == Kind::Mixnet, host, || direct_chosen(pid), resolve) {
        Ok(ip) => finish_host::finish(pid, op, req, key, ip, port, tx),
        Err(errno) => {
            if errno == E_NAME_REFUSED {
                debug_line(NAME_REFUSED.as_ref());
            }
            status_host::status(pid, op, req, errno, tx)
        }
    }
}
