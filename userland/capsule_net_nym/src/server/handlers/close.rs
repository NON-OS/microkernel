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

//! `OP_CLOSE`: close the session of the caller by id, `E_NO_SESSION` if it holds none.

use crate::protocol::{E_NO_SESSION, E_OK, OP_CLOSE};
use crate::server::handlers::io::u32_at;
use crate::server::parse_req::Request;
use crate::server::respond::respond;
use crate::state::TABLE;

pub fn handle(pid: u32, req: &Request, body: &[u8], tx: &mut [u8]) {
    let id = match u32_at(body, 0) {
        Ok(id) => id,
        Err(e) => return respond(pid, OP_CLOSE, e, req.request_id, 0, tx),
    };
    let errno = if TABLE.lock().close(pid, id) { E_OK } else { E_NO_SESSION };
    respond(pid, OP_CLOSE, errno, req.request_id, 0, tx);
}
