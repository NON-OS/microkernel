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

//! `OP_LISTEN_INBOX`: a session takes the mail other clients seal to the
//! address of this client. One session at a time; a second gets `E_BUSY`.
//! Body: the session id.

use super::io::u32_at;
use crate::protocol::{E_BUSY, E_NO_SESSION, E_OK, E_PERM, OP_LISTEN_INBOX};
use crate::server::parse_req::Request;
use crate::server::respond::respond;
use crate::state::{INBOX, TABLE};

pub fn handle(pid: u32, req: &Request, body: &[u8], tx: &mut [u8]) {
    let id = match u32_at(body, 0) {
        Ok(id) => id,
        Err(e) => return respond(pid, OP_LISTEN_INBOX, e, req.request_id, 0, tx),
    };
    if !inbox_allowed(pid) {
        return respond(pid, OP_LISTEN_INBOX, E_PERM, req.request_id, 0, tx);
    }
    // The table is held while the inbox is taken, so the session cannot
    // close between being found and being named the holder.
    let table = TABLE.lock();
    let errno = match table.serial_of(pid, id) {
        None => E_NO_SESSION,
        Some(serial) if INBOX.lock().claim(serial) => E_OK,
        Some(_) => E_BUSY,
    };
    drop(table);
    respond(pid, OP_LISTEN_INBOX, errno, req.request_id, 0, tx);
}

/// Whether the process `pid` may take the inbox.
///
/// NKA-2026-154 part B: the one place that decides it. Every caller is let
/// through for now; the change that follows replaces this body with a check
/// of a grant the kernel signed for `pid`, and nothing else here moves.
pub fn inbox_allowed(pid: u32) -> bool {
    let _ = pid;
    true
}
