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
//! WATCH, UNWATCH and ARM (watch/serve.rs does the work).

use crate::protocol::{E_BAD_LEN, E_NO_HANDLE, E_OK, OP_ARM, OP_UNWATCH, OP_WATCH};
use crate::server::parse_req::Request;
use crate::server::respond::respond;
use crate::sockets::{SocketKey, SOCKETS};
use crate::watch;

const OUT: usize = 20;

pub fn handle_watch(pid: u32, req: &Request, body: &[u8], tx: &mut [u8]) {
    match watch::watch(pid, body) {
        Ok(level) => {
            tx[OUT] = level;
            respond(pid, OP_WATCH, E_OK, req.request_id, 1, tx);
        }
        Err(errno) => {
            respond(pid, OP_WATCH, errno, req.request_id, 0, tx);
        }
    }
}

pub fn handle_unwatch(pid: u32, req: &Request, body: &[u8], tx: &mut [u8]) {
    let errno = match watch::body::unwatch(body) {
        None => E_BAD_LEN,
        Some(handle) => match SOCKETS.with(SocketKey { pid, handle }, |s| *s) {
            None => E_NO_HANDLE,
            Some(sock) => {
                watch::unwatch(&sock, true);
                E_OK
            }
        },
    };
    respond(pid, OP_UNWATCH, errno, req.request_id, 0, tx);
}

/// ARM from the waiter thread itself: `pid` is the sender the kernel
/// stamps, so a thread can only ever arm its own doorbells.
pub fn handle_arm(pid: u32, req: &Request, body: &[u8], tx: &mut [u8]) {
    let (errno, n) = match watch::arm(pid, body, &mut tx[OUT..]) {
        Ok(n) if n > 0 => (E_OK, n),
        Ok(_) => (E_BAD_LEN, 0),
        Err(e) => (e, 0),
    };
    respond(pid, OP_ARM, errno, req.request_id, n as u32, tx);
}
