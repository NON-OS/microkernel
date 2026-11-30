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
//! Writing an IPv4 header with its checksum.

use super::MIN_HEADER;
use crate::checksum;

/// Write a 20-byte header for `payload_len` bytes into `out`, checksum
/// included, Don't Fragment set: its length, or None when `out` is short or
/// the packet would exceed 65535 bytes.
pub fn write(
    out: &mut [u8],
    id: u16,
    ttl: u8,
    proto: u8,
    src: [u8; 4],
    dst: [u8; 4],
    payload_len: usize,
) -> Option<usize> {
    let total = u16::try_from(MIN_HEADER + payload_len).ok()?;
    let h = out.get_mut(..MIN_HEADER)?;
    h[0] = 0x45;
    h[1] = 0;
    h[2..4].copy_from_slice(&total.to_be_bytes());
    h[4..6].copy_from_slice(&id.to_be_bytes());
    h[6..8].copy_from_slice(&0x4000u16.to_be_bytes());
    h[8] = ttl;
    h[9] = proto;
    h[10..12].fill(0);
    h[12..16].copy_from_slice(&src);
    h[16..20].copy_from_slice(&dst);
    let c = checksum::of(h);
    h[10..12].copy_from_slice(&c.to_be_bytes());
    Some(MIN_HEADER)
}
