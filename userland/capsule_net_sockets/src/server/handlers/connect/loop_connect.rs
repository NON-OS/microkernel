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

//! A stream connect to 127.0.0.0/8: paired at once with the loopback
//! listener on its port (loopback/listen.rs), or refused when none holds
//! it. Whichever form asked, blocking or not, it is answered now.

use crate::server::parse_req::Request;
use crate::server::respond::respond;
use crate::sockets::SocketKey;

pub fn loop_connect(pid: u32, op: u16, req: &Request, key: SocketKey, port: u16, tx: &mut [u8]) {
    let errno = match crate::loopback::listen::connect(key, port) {
        Ok(()) => crate::protocol::E_OK,
        Err(e) => e,
    };
    respond(pid, op, errno, req.request_id, 0, tx);
}
