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

//! `OP_RECV`: hand back what is queued for the session, up to the reply buffer, after
//! draining the gateway for at most 250 ms if nothing is.

use super::recv_drain::drain_stream;
use crate::protocol::{E_BAD_LEN, E_NO_SESSION, E_OK, E_RX_EMPTY, MIX_PAYLOAD_MAX, OP_RECV};
use crate::server::handlers::io::u32_at;
use crate::server::parse_req::Request;
use crate::server::request::current;
use crate::server::respond::{respond, respond_to};
use crate::state::TABLE;

/// How long the read of a caller is allowed to hold the server open on an empty
/// link. A mixnet round trip runs to seconds, so a read that waited for one
/// would stop the capsule answering anyone else for that long. The idle pump
/// is what actually catches a late reply; this only saves a caller whose
/// answer is already on its way.
pub(super) const CLIENT_WAIT_MS: i64 = 250;

pub fn handle(pid: u32, req: &Request, body: &[u8], tx: &mut [u8]) {
    let session_id = match u32_at(body, 0) {
        Ok(id) => id,
        Err(e) => return respond(pid, OP_RECV, e, req.request_id, 0, tx),
    };
    if deliver_queued(pid, req, session_id, tx) {
        return;
    }
    drain_stream(CLIENT_WAIT_MS);
    if deliver_queued(pid, req, session_id, tx) {
        return;
    }
    respond(pid, OP_RECV, E_RX_EMPTY, req.request_id, 0, tx);
}

fn deliver_queued(pid: u32, req: &Request, id: u32, tx: &mut [u8]) -> bool {
    if tx.len() < 20 + MIX_PAYLOAD_MAX {
        respond(pid, OP_RECV, E_BAD_LEN, req.request_id, 0, tx);
        return true;
    }
    // Ask for only what will fit. The rest stays queued rather than being
    // taken and dropped, so a long answer arrives across several reads
    // instead of not at all.
    let room = tx.len().saturating_sub(20);
    let msg = TABLE.lock().with_mut(pid, id, |s| s.take_part(room));
    match msg {
        Some(Some(part)) if 20 + part.bytes.len() <= tx.len() => {
            let len = part.bytes.len();
            tx[20..20 + len].copy_from_slice(&part.bytes);
            // Taken for good only once the answer reached the reader: one
            // that gave up waiting gets the bytes on its next read.
            if !respond_to(current(), OP_RECV, E_OK, req.request_id, len as u32, tx) {
                let _ = TABLE
                    .lock()
                    .with_mut(pid, id, |s| s.put_back(part.bytes, part.cont, part.more));
            }
            true
        }
        Some(_) => false,
        None => {
            respond(pid, OP_RECV, E_NO_SESSION, req.request_id, 0, tx);
            true
        }
    }
}
