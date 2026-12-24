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

//! `emit_status_selfcheck`: encodes the DHCP status body and writes its state
//! code as a `[NET-CORE] lease-status` debug line, without the address.

use nonos_libc::slice::bytes::debug_line;

use crate::iface::dhcp::write_decimal_u8;
use crate::server::handlers::dhcp_status::encode_body;

pub fn emit_status_selfcheck() {
    let mut body = [0u8; 22];
    encode_body(&mut body);
    let state_code = body[0];
    let mut buf = [0u8; 64];
    let mut pos = 0usize;
    for &b in b"[NET-CORE] lease-status state=" {
        buf[pos] = b;
        pos += 1;
    }
    pos = write_decimal_u8::write_decimal_u8(&mut buf, pos, state_code);
    buf[pos] = b'\n';
    debug_line(&buf[..pos + 1]);
}
