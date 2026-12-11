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

//! ACCEPT: a loopback listener hands over its next pair; otherwise the next
//! connection of net.tcp becomes a new stream socket of the process of the
//! listener. The answer names the peer (accept_body, NKA-2026-143).

use crate::clients::tcp;
use crate::protocol::{accept_body, E_NO_HANDLE, E_OK, E_TABLE_FULL, OP_ACCEPT};
use crate::server::handlers::io::u32_at;
use crate::server::parse_req::Request;
use crate::server::respond::respond;
use crate::sockets::{process_of, Kind, RemoteAddr4, SocketKey, SOCKETS};
use crate::state;

use super::passive::{accept_parent, accept_refused};

pub fn handle(pid: u32, req: &Request, body: &[u8], tx: &mut [u8]) {
    let handle = match u32_at(body, 0) {
        Ok(h) => h,
        Err(e) => return status(pid, req, e, tx),
    };
    let Some(sock) = SOCKETS.with(SocketKey::of(pid, handle), |s| *s) else {
        return status(pid, req, E_NO_HANDLE, tx);
    };
    if sock.looped && sock.listening {
        return loop_accept(pid, req, sock.key, tx);
    }
    let parent = match accept_parent(&sock) {
        Ok(parent) => parent,
        Err(errno) => return status(pid, req, errno, tx),
    };
    let (child, peer) = match tcp::accept(state::tcp(), parent) {
        Ok(got) => got,
        Err(tcp_errno) => {
            let (errno, gone) = accept_refused(tcp_errno);
            // No connection waiting now: the next one is news to a watcher.
            crate::watch::rearm_after(SocketKey { pid, handle }, crate::watch::table::READ);
            if gone {
                // Let net.tcp go of it too, should it still hold the port.
                let _ = tcp::close(state::tcp(), parent);
                SOCKETS.with(SocketKey::of(pid, handle), |s| {
                    s.listening = false;
                    s.transport_handle = 0;
                });
            }
            return status(pid, req, errno, tx);
        }
    };
    // The accepted connection is that of the process, as the listener is.
    let Some(key) = SOCKETS.open(process_of(pid), Kind::Stream) else {
        let _ = tcp::close(state::tcp(), child);
        return status(pid, req, E_TABLE_FULL, tx);
    };
    let remote = peer.map(|(ip, port)| RemoteAddr4 { ip, port });
    SOCKETS.with(key, |s| {
        s.transport_handle = child;
        s.bound = true;
        s.remote = remote;
    });
    answer(pid, req, key, tx);
}

/// E_OK with the new handle and its peer (accept_body): the address and
/// port net.core named, or the loopback pair, or zeros when none is known.
fn answer(pid: u32, req: &Request, key: SocketKey, tx: &mut [u8]) {
    let peer = SOCKETS.with(key, |s| s.remote).flatten();
    let (ip, port) = peer.map_or(([0; 4], 0), |r| (r.ip, r.port));
    tx[20..30].copy_from_slice(&accept_body(key.handle, ip, port));
    respond(pid, OP_ACCEPT, E_OK, req.request_id, 10, tx);
}

/// ACCEPT on a loopback listener: the next connection waiting on it.
fn loop_accept(pid: u32, req: &Request, listener: SocketKey, tx: &mut [u8]) {
    match crate::loopback::listen::accept(listener) {
        Ok(key) => answer(pid, req, key, tx),
        Err(errno) => {
            crate::watch::rearm_after(listener, crate::watch::table::READ);
            status(pid, req, errno, tx)
        }
    }
}

fn status(pid: u32, req: &Request, errno: u16, tx: &mut [u8]) {
    respond(pid, OP_ACCEPT, errno, req.request_id, 0, tx);
}
