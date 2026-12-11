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

//! IPv4 address rules: `source_ok` refuses 0/8, 127/8, 224 and above and the
//! the address of host as a source; `same_subnet` compares under a prefix.

pub type Ipv4Addr = [u8; 4];

// Apply a /N prefix to an address. `prefix > 32` saturates to 32.
fn mask_with_prefix(addr: &Ipv4Addr, prefix: u8) -> Ipv4Addr {
    let bits = if prefix > 32 { 32 } else { prefix };
    let host = u32::from_be_bytes(*addr);
    let mask = if bits == 0 { 0 } else { (!0u32).wrapping_shl(32 - bits as u32) };
    (host & mask).to_be_bytes()
}

// Whether a datagram off the wire can have come from `src`, at a host whose
// own address is `local`. No host has a broadcast, multicast, reserved,
// unspecified or loopback address, and none but this one has `local`; RFC
// 1122 3.2.1.3 has a host discard a datagram claiming one of them.
pub fn source_ok(src: &Ipv4Addr, local: &Ipv4Addr) -> bool {
    src[0] != 0 && src[0] != 127 && src[0] < 224 && src != local
}

// True iff `addr` and `other` share the same /prefix subnet.
pub fn same_subnet(addr: &Ipv4Addr, other: &Ipv4Addr, prefix: u8) -> bool {
    mask_with_prefix(addr, prefix) == mask_with_prefix(other, prefix)
}
