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
//! process may read them.

use nonos_libc::slice::service::service_lookup_into;
use nonos_sent_ledger::wire::{page, HEAD, PAGE, RECORD};

use crate::protocol::ip::{E_BAD_LEN, E_OK, E_PERM, MAGIC_NIP4, OP_LIST_SENT};
use crate::sent::SENT;
use crate::server::parse_req::Request;
use crate::server::respond::reply;

/// The service names of the Settings app: its window and its two instance slots.
const READERS: [&[u8]; 3] = [b"app.settings", b"app.settings.1", b"app.settings.2"];

pub fn handle(sender_pid: u32, req: &Request, body: &[u8], tx: &mut [u8]) {
    let answer = |errno: u16, out: &[u8], tx: &mut [u8]| {
        let _ = reply(sender_pid, MAGIC_NIP4, OP_LIST_SENT, errno, req.request_id, out, tx);
    };
    if !READERS.iter().any(|name| owner_pid(name) == Some(sender_pid)) {
        return answer(E_PERM, &[], tx);
    }
    let Some(start) = body.get(..4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]])) else {
        return answer(E_BAD_LEN, &[], tx);
    };
    let mut out = [0u8; HEAD + PAGE * RECORD];
    let n = page(&SENT.lock(), start as usize, &mut out);
    answer(E_OK, &out[..n], tx);
}

fn owner_pid(name: &[u8]) -> Option<u32> {
    let (mut port, mut pid) = (0u32, 0u32);
    let rc = service_lookup_into(name.as_ref(), Some(&mut port), Some(&mut pid));
    (rc >= 0 && pid != 0).then_some(pid)
}
