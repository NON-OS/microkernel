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

//! Which addresses and ports a fetched directory node may carry. Pure, so
//! userland/nym_topology_proofs checks it by path.
//!
//! A hostile directory costs a dead route for a mix, whose hop is sealed to
//! its own key, but a gateway is dialled before any key is used, so a node
//! naming a loopback or private address would have this capsule connect
//! inside the machine or its network. A port above 65535 wrapped with a cast
//! (NKA-2026-155). Both are refused here.

/// Whether `ip` is a public unicast IPv4 address: not this-network,
/// private, shared, loopback, link-local, IETF protocol, documentation,
/// benchmarking, multicast or reserved.
pub fn public_unicast(ip: [u8; 4]) -> bool {
    let [a, b, c, _] = ip;
    !matches!(
        (a, b, c),
        (0, _, _)
            | (10, _, _)
            | (100, 64..=127, _)
            | (127, _, _)
            | (169, 254, _)
            | (172, 16..=31, _)
            | (192, 0, 0)
            | (192, 0, 2)
            | (192, 168, _)
            | (198, 18..=19, _)
            | (198, 51, 100)
            | (203, 0, 113)
            | (224..=255, _, _)
    )
}

/// A port as a directory gives it: 1 to 65535, or nothing.
pub fn port(value: u64) -> Option<u16> {
    match u16::try_from(value) {
        Ok(0) | Err(_) => None,
        Ok(p) => Some(p),
    }
}
