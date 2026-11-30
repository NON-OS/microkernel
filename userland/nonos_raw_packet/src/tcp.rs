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
//! TCP segments (RFC 793, RFC 9293): the header read strictly, with the
//! checksum over the IPv4 pseudo-header.

use crate::checksum;
use crate::ipv4::PROTO_TCP;
use crate::Bad;

mod write;

pub use write::{write, Bare};

pub const MIN_HEADER: usize = 20;
pub const FIN: u8 = 0x01;
pub const SYN: u8 = 0x02;
pub const RST: u8 = 0x04;
pub const PSH: u8 = 0x08;
pub const ACK: u8 = 0x10;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Header {
    pub src_port: u16,
    pub dst_port: u16,
    pub seq: u32,
    pub ack: u32,
    pub header_len: usize,
    pub flags: u8,
    pub window: u16,
}

/// Read a TCP segment carried from `src` to `dst`: a data offset of 20 to
/// 60 bytes that fits, and a checksum that holds.
pub fn parse(seg: &[u8], src: [u8; 4], dst: [u8; 4]) -> Result<Header, Bad> {
    let b = seg.get(..MIN_HEADER).ok_or(Bad::Short)?;
    let header_len = usize::from(b[12] >> 4) * 4;
    if header_len < MIN_HEADER {
        return Err(Bad::Field);
    }
    if seg.len() < header_len {
        return Err(Bad::Short);
    }
    let len = u16::try_from(seg.len()).map_err(|_| Bad::Field)?;
    if !checksum::holds(checksum::sum(checksum::pseudo(src, dst, PROTO_TCP, len), seg)) {
        return Err(Bad::Checksum);
    }
    Ok(Header {
        src_port: u16::from_be_bytes([b[0], b[1]]),
        dst_port: u16::from_be_bytes([b[2], b[3]]),
        seq: u32::from_be_bytes([b[4], b[5], b[6], b[7]]),
        ack: u32::from_be_bytes([b[8], b[9], b[10], b[11]]),
        header_len,
        flags: b[13],
        window: u16::from_be_bytes([b[14], b[15]]),
    })
}
