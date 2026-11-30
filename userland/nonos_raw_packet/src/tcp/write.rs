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
//! Writing a bare TCP header with its checksum.

use super::MIN_HEADER;
use crate::checksum;
use crate::ipv4::PROTO_TCP;

/// The fields of a bare TCP header to write: no options, no payload.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bare {
    pub src: [u8; 4],
    pub dst: [u8; 4],
    pub src_port: u16,
    pub dst_port: u16,
    pub seq: u32,
    pub ack: u32,
    pub flags: u8,
    pub window: u16,
}

/// Write `s` as a 20-byte TCP header into `out`, checksum over the
/// pseudo-header included: its length, or None when `out` is short.
pub fn write(out: &mut [u8], s: &Bare) -> Option<usize> {
    let h = out.get_mut(..MIN_HEADER)?;
    h[0..2].copy_from_slice(&s.src_port.to_be_bytes());
    h[2..4].copy_from_slice(&s.dst_port.to_be_bytes());
    h[4..8].copy_from_slice(&s.seq.to_be_bytes());
    h[8..12].copy_from_slice(&s.ack.to_be_bytes());
    h[12] = 5 << 4;
    h[13] = s.flags;
    h[14..16].copy_from_slice(&s.window.to_be_bytes());
    h[16..20].fill(0);
    let acc = checksum::sum(checksum::pseudo(s.src, s.dst, PROTO_TCP, MIN_HEADER as u16), h);
    h[16..18].copy_from_slice(&checksum::finish(acc).to_be_bytes());
    Some(MIN_HEADER)
}
