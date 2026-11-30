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
//! The datagram header an ICMP error message quotes.

use super::HEADER;
use crate::ipv4;
use crate::Bad;

/// For an error message, the IP header of the datagram it is about and its
/// first eight payload bytes (RFC 792 quotes at least those): the header,
/// and those bytes. Not a whole packet, so its total length is not checked
/// against what is quoted.
pub fn quoted(msg: &[u8]) -> Result<(ipv4::Header, &[u8]), Bad> {
    let q = msg.get(HEADER..).ok_or(Bad::Short)?;
    let b = q.get(..ipv4::MIN_HEADER).ok_or(Bad::Short)?;
    if b[0] >> 4 != 4 {
        return Err(Bad::Field);
    }
    let header_len = usize::from(b[0] & 0x0F) * 4;
    if header_len < ipv4::MIN_HEADER {
        return Err(Bad::Field);
    }
    let after = q.get(header_len..header_len + 8).ok_or(Bad::Short)?;
    let h = ipv4::Header {
        header_len,
        total_len: usize::from(u16::from_be_bytes([b[2], b[3]])),
        ttl: b[8],
        proto: b[9],
        src: [b[12], b[13], b[14], b[15]],
        dst: [b[16], b[17], b[18], b[19]],
        fragment: u16::from_be_bytes([b[6], b[7]]) & 0x3FFF != 0,
    };
    Ok((h, after))
}
