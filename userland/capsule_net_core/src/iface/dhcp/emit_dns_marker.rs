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

//! Says on the log how many DNS servers the lease named, so a photo shows
//! whether names can resolve. Never which ones: the log keeps no address.

use nonos_libc::slice::bytes::debug_line;

use crate::state::DNS_SERVERS;

/// The line for a lease that named `named` servers.
pub fn dns_line(named: usize) -> &'static [u8] {
    match named {
        0 => b"[NET-CORE] lease dns none; names will not resolve\n",
        1 => b"[NET-CORE] lease dns: one server\n",
        2 => b"[NET-CORE] lease dns: two servers\n",
        _ => b"[NET-CORE] lease dns: three or more servers\n",
    }
}

pub fn emit_dns_marker(servers: &[[u8; 4]; DNS_SERVERS]) {
    debug_line(dns_line(servers.iter().filter(|s| **s != [0; 4]).count()));
}
