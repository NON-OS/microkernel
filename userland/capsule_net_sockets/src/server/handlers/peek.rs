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

//! PEEK: what the next RECV would hand back, left for it. The body is
//! those of RECV, handle u32, seq u32, want u32, seq the number the reader next
//! RECV will carry; the answer is RECV too: bytes, an empty answer at the
//! end of a stream, or RX_EMPTY with nothing yet. A read of that number
//! whose answer was lost comes first in the stream, so it is the answer.

use alloc::vec;

use crate::protocol::{E_NO_HANDLE, E_OK, E_RX_EMPTY, OP_PEEK};
use crate::server::handlers::held;
use crate::server::handlers::io::u32_at;
use crate::server::handlers::recv::recv_socket;
use crate::server::handlers::recv_cap::{recv_cap, RECV_MAX};
use crate::server::handlers::recv_replay;
use crate::server::parse_req::Request;
use crate::server::respond::respond;
use crate::sockets::{Kind, SocketKey, SOCKETS};

pub fn handle(pid: u32, req: &Request, body: &[u8], tx: &mut [u8]) {
    let handle = match u32_at(body, 0) {
        Ok(handle) => handle,
        Err(e) => return status(pid, req, e, tx),
    };
    let want = recv_cap(body).min(tx.len().saturating_sub(20));
    let key = SocketKey::of(pid, handle);
    let Some(sock) = SOCKETS.with(key, |s| *s) else {
        return status(pid, req, E_NO_HANDLE, tx);
    };
    if super::shut::halves(key) & super::shut::READ != 0 {
        respond(pid, OP_PEEK, E_OK, req.request_id, 0, tx);
        return;
    }
    if let Ok(seq) = u32_at(body, 4) {
        match recv_replay::again(key, seq, &mut tx[20..20 + want]) {
            Ok(Some(n)) => {
                respond(pid, OP_PEEK, E_OK, req.request_id, n as u32, tx);
                return;
            }
            Err(e) => return status(pid, req, e, tx),
            Ok(None) => {}
        }
    }
    let datagram = sock.kind == Kind::Datagram;
    let have = held::len(key);
    // A datagram is held whole, so one is taken only when none is; a stream
    // is topped up to what this peek wants.
    let short = if datagram { have == 0 } else { have < want };
    if short {
        let mut more = vec![0u8; if datagram { RECV_MAX } else { want - have }];
        match recv_socket(sock, &mut more) {
            Ok(n) => held::add(key, &more[..n]),
            Err(e) if have == 0 => {
                if e == E_RX_EMPTY {
                    crate::watch::rearm_after(key, crate::watch::table::READ);
                }
                return status(pid, req, e, tx);
            }
            // Bytes are held already: they are the answer, and whatever kept
            // the transport from adding to them is the next read to report.
            Err(_) => {}
        }
    }
    let n = held::look(key, &mut tx[20..20 + want]);
    respond(pid, OP_PEEK, E_OK, req.request_id, n as u32, tx);
}

fn status(pid: u32, req: &Request, errno: u16, tx: &mut [u8]) {
    respond(pid, OP_PEEK, errno, req.request_id, 0, tx);
}
