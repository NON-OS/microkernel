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

//! `emit_lease_marker`: writes the `[NET-CORE] lease` debug line. It says
//! that a lease is held and whether it named a gateway, never an address:
//! the log is no place for this machine's place on a network.

use nonos_libc::slice::bytes::debug_line;

/// The line for a lease that names a gateway (`gateway`) or none.
pub const fn lease_line(gateway: bool) -> &'static [u8] {
    if gateway {
        b"[NET-CORE] lease held, with a gateway\n"
    } else {
        b"[NET-CORE] lease held, with no gateway\n"
    }
}

pub fn emit_lease_marker(gw: [u8; 4]) {
    debug_line(lease_line(gw != [0; 4]));
}
