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
//! The address of this client on the mixnet, for a caller to give out:
//! its identity, the key messages to it are sealed to, and the gateway the
//! session reaches the mixnet through. Body: the session id.

use super::io::u32_at;
use crate::protocol::{E_CRYPTO, E_NO_SESSION, E_OK, OP_ADDRESS};
use crate::server::parse_req::Request;
use crate::server::respond::respond;
use crate::state::{client_encryption, client_identity, TABLE};

pub fn handle(pid: u32, req: &Request, body: &[u8], tx: &mut [u8]) {
    let id = match u32_at(body, 0) {
        Ok(id) => id,
        Err(e) => return respond(pid, OP_ADDRESS, e, req.request_id, 0, tx),
    };
    let Some(gateway) = TABLE.lock().with_mut(pid, id, |s| s.gateway.identity) else {
        return respond(pid, OP_ADDRESS, E_NO_SESSION, req.request_id, 0, tx);
    };
    let (Some(identity), Some(encryption)) = (client_identity(), client_encryption()) else {
        return respond(pid, OP_ADDRESS, E_CRYPTO, req.request_id, 0, tx);
    };
    if tx.len() < 20 + 96 {
        return respond(pid, OP_ADDRESS, E_CRYPTO, req.request_id, 0, tx);
    }
    tx[20..52].copy_from_slice(&identity.public);
    tx[52..84].copy_from_slice(&encryption.public);
    tx[84..116].copy_from_slice(&gateway);
    respond(pid, OP_ADDRESS, E_OK, req.request_id, 96, tx);
}
