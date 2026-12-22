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

//! Who may send and take packets of each protocol through net.ip. Any
//! process holding net.ip's endpoint can ask, and a packet carries another
//! process's connection: TCP segments are net.tcp's, UDP datagrams
//! net.udp's. Taken by anyone else they would be read (and lost to their
//! owner), and sent by anyone else they would be forged into its
//! connections. ICMP is the echo the terminal and nsh's front send, which
//! has no owning service; it leaves in the clear, so it is sent only on the
//! Direct route, as net.core sends it. Every other protocol, and a poll that
//! names no protocol, is refused: no client of net.ip asks for either. Pure,
//! so the host proofs hold it.

pub const PROTO_ICMP: u8 = 1;
pub const PROTO_TCP: u8 = 6;
pub const PROTO_UDP: u8 = 17;

/// Whether `sender` may send or take `proto` packets, given the pids the
/// registry holds for net.tcp and net.udp (None when not registered).
pub fn may_carry(proto: Option<u8>, sender: u32, tcp: Option<u32>, udp: Option<u32>) -> bool {
    let owner = |pid: Option<u32>| sender != 0 && pid == Some(sender);
    match proto {
        Some(PROTO_ICMP) => true,
        Some(PROTO_TCP) => owner(tcp),
        Some(PROTO_UDP) => owner(udp),
        _ => false,
    }
}

/// Whether a `proto` packet may be sent with `direct` the route chosen now:
/// ICMP only on Direct, every other protocol as `may_carry` says.
pub fn route_admits(proto: u8, direct: bool) -> bool {
    proto != PROTO_ICMP || direct
}
