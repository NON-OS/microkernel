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
//! UDP datagrams (RFC 768): the header read strictly, its checksum checked
//! over the IPv4 pseudo-header when the sender set one (0 means none).

use crate::checksum;
use crate::ipv4::PROTO_UDP;
use crate::Bad;

pub const HEADER: usize = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Header {
    pub src_port: u16,
    pub dst_port: u16,
    /// The length field: header and data, no more than the bytes given.
    pub len: usize,
}

/// Read a UDP datagram carried from `src` to `dst`: a length of at least
/// the header that fits, and a checksum that holds unless it is 0.
pub fn parse(dgram: &[u8], src: [u8; 4], dst: [u8; 4]) -> Result<Header, Bad> {
    let b = dgram.get(..HEADER).ok_or(Bad::Short)?;
    let len = usize::from(u16::from_be_bytes([b[4], b[5]]));
    if len < HEADER {
        return Err(Bad::Field);
    }
    let body = dgram.get(..len).ok_or(Bad::Short)?;
    let sent = u16::from_be_bytes([b[6], b[7]]);
    if sent != 0 {
        let acc = checksum::sum(checksum::pseudo(src, dst, PROTO_UDP, len as u16), body);
        if !checksum::holds(acc) {
            return Err(Bad::Checksum);
        }
    }
    Ok(Header {
        src_port: u16::from_be_bytes([b[0], b[1]]),
        dst_port: u16::from_be_bytes([b[2], b[3]]),
        len,
    })
}
