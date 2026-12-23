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

// The ports a bind to port 0 tries. net.sockets refuses port 0 for a
// stream socket, and for a datagram socket picks a free port without saying
// which, so a listener on an ephemeral port, the usual way a test server is
// made, failed, and a UDP socket's local_addr said port 0. Here, as a Unix
// kernel does, port 0 means a free port from the dynamic range (49152-65535,
// RFC 6335): tried from a random point in it, one after another, until one
// binds. The caller then knows the port it got, so local_addr names it.

use super::consts::OP_BIND;
use super::status::another_port_may_bind;
use super::{endpoint, err, sk};
use crate::io;
use crate::sys::random::fill_bytes;

const FIRST: u32 = 49152;
const COUNT: u32 = 65536 - FIRST;
// Enough that a bind fails only when the range is all but full: net.core
// holds 16 UDP ports and 4 listeners.
const TRIES: u32 = 64;

/// The ports to try for `port`: itself, or for 0, TRIES ports of the
/// dynamic range from a random one, wrapping round its end.
fn candidates(port: u16) -> impl Iterator<Item = u16> {
    let start = if port == 0 {
        let mut b = [0u8; 4];
        fill_bytes(&mut b);
        u32::from_le_bytes(b) % COUNT
    } else {
        0
    };
    let tries = if port == 0 { TRIES } else { 1 };
    (0..tries).map(move |i| if port == 0 { (FIRST + (start + i) % COUNT) as u16 } else { port })
}

/// Binds `handle` to `ip` and `port`, or for port 0 to the first free port
/// of the candidates, and names the port it got.
pub(crate) fn bind_port(handle: u32, ip: [u8; 4], port: u16) -> io::Result<u16> {
    let mut last = err("no port");
    for p in candidates(port) {
        match sk(OP_BIND, &endpoint(handle, ip, p), 0) {
            Ok(_) => return Ok(p),
            Err(e) if another_port_may_bind(&e) => last = e,
            Err(e) => return Err(e),
        }
    }
    Err(last)
}
