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
//! WATCH, UNWATCH and ARM on net.tcp: a connection or a listener the caller
//! holds, watched for the caller itself (watch/).

use crate::listeners;
use crate::protocol::tcp::{
    E_BAD_LEN, E_NO_ROOM, E_NO_SOCKET, E_OK, MAGIC_NTCP, OP_ARM, OP_UNWATCH, OP_WATCH,
};
use crate::server::parse_req::Request;
use crate::server::respond::reply;
use crate::watch::{self, body, key::Watched, table::Refused};

/// The key a handle names for `owner`: listener and connection handles
/// are told apart by number (listeners.rs).
fn key(owner: u32, index: u32) -> Watched {
    if listeners::is_listener(index) {
        Watched::Listener { owner, index }
    } else {
        Watched::Conn { owner, index }
    }
}

pub fn handle_watch(sender_pid: u32, req: &Request, body: &[u8], tx: &mut [u8]) {
    let answer = match body::watch_tcp(body) {
        None => Err(E_BAD_LEN),
        Some((index, interest, token)) => {
            watch::watch(key(sender_pid, index), interest, token, sender_pid).map_err(|e| match e {
                None => E_NO_SOCKET,
                Some(Refused::BadInterest) => E_BAD_LEN,
                Some(Refused::Full) => E_NO_ROOM,
            })
        }
    };
    let _ = match answer {
        Ok(level) => reply(sender_pid, MAGIC_NTCP, OP_WATCH, E_OK, req.request_id, &[level], tx),
        Err(errno) => reply(sender_pid, MAGIC_NTCP, OP_WATCH, errno, req.request_id, &[], tx),
    };
}

pub fn handle_unwatch(sender_pid: u32, req: &Request, body: &[u8], tx: &mut [u8]) {
    let errno = match body::unwatch_tcp(body) {
        None => E_BAD_LEN,
        Some(index) => {
            watch::unwatch(key(sender_pid, index));
            E_OK
        }
    };
    let _ = reply(sender_pid, MAGIC_NTCP, OP_UNWATCH, errno, req.request_id, &[], tx);
}

pub fn handle_arm(sender_pid: u32, req: &Request, body: &[u8], tx: &mut [u8]) {
    arm(sender_pid, req, body, tx, MAGIC_NTCP, OP_ARM, E_BAD_LEN);
}

/// ARM on either service: the reply carries what the caller is yet to be
/// told, as a doorbell under seq 0.
pub fn arm(
    sender_pid: u32,
    req: &Request,
    body: &[u8],
    tx: &mut [u8],
    magic: u32,
    op: u16,
    bad: u16,
) {
    let Some(seq) = body::arm(body) else {
        let _ = reply(sender_pid, magic, op, bad, req.request_id, &[], tx);
        return;
    };
    let mut out = [0u8; watch::doorbell::HEADER + watch::CAP * watch::doorbell::ENTRY];
    let n = watch::arm(sender_pid, seq, &mut out);
    let _ = reply(sender_pid, magic, op, E_OK, req.request_id, &out[..n], tx);
}
