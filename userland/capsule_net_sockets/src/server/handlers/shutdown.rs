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

//! SHUTDOWN: handle u32, how u8 (0 read, 1 write, 2 both). Shutting the
//! write half asks net.tcp to send FIN after what was written (its op 8,
//! which both stacks serve) and keeps the connection to read; shutting the
//! read half is this service alone (shut.rs). Only a connected stream has
//! halves to shut.

use crate::clients::tcp;
use crate::protocol::OP_SHUTDOWN;
use crate::protocol::{E_BAD_KIND, E_BAD_LEN, E_NOT_CONNECTED, E_NO_HANDLE, E_NO_TRANSPORT, E_OK};
use crate::server::handlers::io::u32_at;
use crate::server::handlers::{held, shut};
use crate::server::parse_req::Request;
use crate::server::respond::respond;
use crate::sockets::{Kind, SocketKey, SOCKETS};
use crate::state;

pub fn handle(pid: u32, req: &Request, body: &[u8], tx: &mut [u8]) {
    let (handle, how) = match (u32_at(body, 0), body.get(4).copied().and_then(shut::halves_of)) {
        (Ok(handle), Some(how)) => (handle, how),
        (Err(e), _) => return status(pid, req, e, tx),
        (Ok(_), None) => return status(pid, req, E_BAD_LEN, tx),
    };
    let key = SocketKey::of(pid, handle);
    let Some(sock) = SOCKETS.with(key, |s| *s) else {
        return status(pid, req, E_NO_HANDLE, tx);
    };
    if sock.kind != Kind::Stream {
        return status(pid, req, E_BAD_KIND, tx);
    }
    if sock.transport_handle == 0 && !sock.tunnel && !sock.looped {
        return status(pid, req, E_NOT_CONNECTED, tx);
    }
    // FIN goes once: a second shutdown of the write half has nothing to send.
    // Neither proxy carries a half close, so the write half of a tunnel is shut
    // here alone and the far end learns the end when the socket closes.
    let fin = how & shut::WRITE != 0 && shut::halves(key) & shut::WRITE == 0;
    if fin && sock.looped {
        crate::loopback::stream::finish(key);
    }
    if fin
        && !sock.tunnel
        && !sock.looped
        && tcp::shutdown(state::tcp(), sock.transport_handle).is_err()
    {
        return status(pid, req, E_NO_TRANSPORT, tx);
    }
    if how & shut::READ != 0 {
        held::release(key);
    }
    shut::shut(key, how);
    status(pid, req, E_OK, tx);
}

fn status(pid: u32, req: &Request, errno: u16, tx: &mut [u8]) {
    respond(pid, OP_SHUTDOWN, errno, req.request_id, 0, tx);
}
