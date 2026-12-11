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

//! `OP_SET_AUTHORITY` (admin only): install the authority key and reset every session.

use crate::protocol::{E_BAD_LEN, E_OK, E_PERM, OP_SET_AUTHORITY};
use crate::server::authz::admin;
use crate::server::parse_req::Request;
use crate::server::respond::respond;
use crate::state::{self, TABLE};

pub fn handle(pid: u32, req: &Request, body: &[u8], tx: &mut [u8]) {
    if !admin(pid) {
        return respond(pid, OP_SET_AUTHORITY, E_PERM, req.request_id, 0, tx);
    }
    if !state::install_authority(body) {
        return respond(pid, OP_SET_AUTHORITY, E_BAD_LEN, req.request_id, 0, tx);
    }
    TABLE.lock().reset_sessions();
    respond(pid, OP_SET_AUTHORITY, E_OK, req.request_id, 0, tx);
}
