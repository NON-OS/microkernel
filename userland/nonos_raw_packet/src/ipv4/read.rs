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
//! Reading an IPv4 header strictly.

use super::{Header, MIN_HEADER};
use crate::checksum;
use crate::Bad;

/// Read an IPv4 packet: version 4, a header length of 20 to 60 bytes that
/// fits, a total length that covers the header and fits in `buf`, and a
/// header checksum that holds. Bytes past the total length (link padding)
/// are not the packet's.
pub fn parse(buf: &[u8]) -> Result<Header, Bad> {
    let b = buf.get(..MIN_HEADER).ok_or(Bad::Short)?;
    if b[0] >> 4 != 4 {
        return Err(Bad::Field);
    }
    let header_len = usize::from(b[0] & 0x0F) * 4;
    if header_len < MIN_HEADER {
        return Err(Bad::Field);
    }
    let total_len = usize::from(u16::from_be_bytes([b[2], b[3]]));
    if total_len < header_len {
        return Err(Bad::Field);
    }
    if buf.len() < total_len {
        return Err(Bad::Short);
    }
    if !checksum::holds(checksum::sum(0, &buf[..header_len])) {
        return Err(Bad::Checksum);
    }
    let flags_frag = u16::from_be_bytes([b[6], b[7]]);
    Ok(Header {
        header_len,
        total_len,
        ttl: b[8],
        proto: b[9],
        src: [b[12], b[13], b[14], b[15]],
        dst: [b[16], b[17], b[18], b[19]],
        fragment: flags_frag & 0x2000 != 0 || flags_frag & 0x1FFF != 0,
    })
}
