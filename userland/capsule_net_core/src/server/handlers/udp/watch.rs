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
//! WATCH, UNWATCH and ARM on net.udp: a port the caller has bound, watched
//! for the caller itself (watch/).

use crate::protocol::udp::{
    E_BAD_LEN, E_NO_ROOM, E_NO_SOCKET, E_OK, MAGIC_NUDP, OP_ARM, OP_UNWATCH, OP_WATCH,
};
use crate::server::handlers::tcp::watch::arm;
use crate::server::parse_req::Request;
use crate::server::respond::reply;
use crate::watch::{self, body, key::Watched, table::Refused};

pub fn handle_watch(sender_pid: u32, req: &Request, body: &[u8], tx: &mut [u8]) {
    let answer = match body::watch_udp(body) {
        None => Err(E_BAD_LEN),
        Some((port, interest, token)) => {
            let key = Watched::Udp { owner: sender_pid, port };
            watch::watch(key, interest, token, sender_pid).map_err(|e| match e {
                None => E_NO_SOCKET,
                Some(Refused::BadInterest) => E_BAD_LEN,
                Some(Refused::Full) => E_NO_ROOM,
            })
        }
    };
    let _ = match answer {
        Ok(level) => reply(sender_pid, MAGIC_NUDP, OP_WATCH, E_OK, req.request_id, &[level], tx),
        Err(errno) => reply(sender_pid, MAGIC_NUDP, OP_WATCH, errno, req.request_id, &[], tx),
    };
}

pub fn handle_unwatch(sender_pid: u32, req: &Request, body: &[u8], tx: &mut [u8]) {
    let errno = match body::unwatch_udp(body) {
        None => E_BAD_LEN,
        Some(port) => {
            watch::unwatch(Watched::Udp { owner: sender_pid, port });
            E_OK
        }
    };
    let _ = reply(sender_pid, MAGIC_NUDP, OP_UNWATCH, errno, req.request_id, &[], tx);
}

pub fn handle_arm(sender_pid: u32, req: &Request, body: &[u8], tx: &mut [u8]) {
    arm(sender_pid, req, body, tx, MAGIC_NUDP, OP_ARM, E_BAD_LEN);
}
