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
//! Raw packets for net.raw, read strictly: every reader returns `Bad` on
//! ICMP messages for IPv4 (RFC 792): type, code and the checksum over the
//! whole message, and, for an error, the header of the datagram it is about.

use crate::checksum;
use crate::Bad;

mod quoted;

pub use quoted::quoted;

pub const HEADER: usize = 8;
pub const ECHO_REPLY: u8 = 0;
pub const DEST_UNREACHABLE: u8 = 3;
pub const ECHO_REQUEST: u8 = 8;
pub const TIME_EXCEEDED: u8 = 11;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Header {
    pub kind: u8,
    pub code: u8,
    /// The four bytes after the checksum: id and sequence for an echo.
    pub rest: [u8; 4],
}

/// Read an ICMP message whose checksum holds.
pub fn parse(msg: &[u8]) -> Result<Header, Bad> {
    let b = msg.get(..HEADER).ok_or(Bad::Short)?;
    if !checksum::holds(checksum::sum(0, msg)) {
        return Err(Bad::Checksum);
    }
    Ok(Header { kind: b[0], code: b[1], rest: [b[4], b[5], b[6], b[7]] })
}

/// Whether `kind` reports an error about a datagram this host sent.
pub fn is_error(kind: u8) -> bool {
    matches!(kind, DEST_UNREACHABLE | TIME_EXCEEDED | 4 | 5 | 12)
}
