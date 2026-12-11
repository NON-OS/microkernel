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

//! OP_LIST_SENT: a page of the sent ledger, for the Settings app alone. The
//! destinations say where this machine has been talking, so no other
//! process may read them. The body is the u32 index the page starts at.

use crate::protocol::{Request, E_BAD_LEN, E_OK, E_PERM, HDR_LEN, OP_LIST_SENT};
use crate::sent::{wire, SENT};
use crate::server::authz::authorized_any;
use crate::server::respond::{respond, respond_status_only};

/// The service names of the Settings app: its window and its two instance slots.
const READERS: [&[u8]; 3] = [b"app.settings", b"app.settings.1", b"app.settings.2"];

pub fn handle(sender_pid: u32, req: &Request, body: &[u8], tx: &mut [u8]) {
    if !authorized_any(sender_pid, &READERS) {
        let _ = respond_status_only(sender_pid, OP_LIST_SENT, E_PERM, req.request_id, tx);
        return;
    }
    let Some(start) = body.get(..4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]])) else {
        let _ = respond_status_only(sender_pid, OP_LIST_SENT, E_BAD_LEN, req.request_id, tx);
        return;
    };
    let n = wire::page(&SENT.lock(), start as usize, &mut tx[HDR_LEN..]);
    let _ = respond(sender_pid, OP_LIST_SENT, E_OK, req.request_id, n as u32, tx);
}
