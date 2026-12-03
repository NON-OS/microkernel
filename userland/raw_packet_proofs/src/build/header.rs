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
//! Header edits that keep the IPv4 header checksum right.

use nonos_raw_packet::checksum;

/// Set a header byte and put the IPv4 header checksum right again.
pub fn set(p: &mut [u8], at: usize, value: u8) {
    p[at] = value;
    reheader(p);
}

pub fn reheader(p: &mut [u8]) {
    let hl = usize::from(p[0] & 0x0F) * 4;
    p[10..12].fill(0);
    let c = checksum::of(&p[..hl]);
    p[10..12].copy_from_slice(&c.to_be_bytes());
}
