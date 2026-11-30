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
//! The internet checksum (RFC 1071): the ones' complement of the ones'
//! complement sum of 16-bit big-endian words, an odd byte padded with zero.

/// The running ones' complement sum of `data`, before folding.
pub fn sum(mut acc: u32, data: &[u8]) -> u32 {
    let mut words = data.chunks_exact(2);
    for w in &mut words {
        acc = acc.wrapping_add(u32::from(u16::from_be_bytes([w[0], w[1]])));
        acc = (acc & 0xFFFF) + (acc >> 16);
    }
    if let [last] = words.remainder() {
        acc = acc.wrapping_add(u32::from(*last) << 8);
        acc = (acc & 0xFFFF) + (acc >> 16);
    }
    acc
}

/// Fold a running sum to 16 bits and complement it: the checksum to write.
pub fn finish(mut acc: u32) -> u16 {
    while acc >> 16 != 0 {
        acc = (acc & 0xFFFF) + (acc >> 16);
    }
    !(acc as u16)
}

/// The checksum of `data` alone.
pub fn of(data: &[u8]) -> u16 {
    finish(sum(0, data))
}

/// Whether `data`, checksum field included, sums to all ones: the
/// receiver's check.
pub fn holds(acc: u32) -> bool {
    finish(acc) == 0
}

/// The IPv4 pseudo-header TCP and UDP sum over (RFC 793, RFC 768).
pub fn pseudo(src: [u8; 4], dst: [u8; 4], proto: u8, len: u16) -> u32 {
    let mut acc = sum(0, &src);
    acc = sum(acc, &dst);
    acc = sum(acc, &[0, proto]);
    sum(acc, &len.to_be_bytes())
}
