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
//! How a connect leaves, decided before anything is sent. A stream or
//! Destinations no Tor or Nym exit can reach for this machine: this host
//! and its own networks. Sent into a tunnel they could only fail at the
//! exit, and they would tell the exit something about the local network,
//! so a stream to one is refused off Direct (addr_route.rs) and reaches it
//! only on Direct. Pure, so the host proofs hold it.

/// Whether `ip` is a local, private or reserved IPv4 address: this network
/// (0.0.0.0/8), RFC 1918 (10/8, 172.16/12, 192.168/16), shared address space
/// (100.64/10, RFC 6598), loopback (127/8), link-local (169.254/16),
/// multicast (224/4) or reserved (240/4, RFC 1112, broadcast among them).
pub fn local_only(ip: [u8; 4]) -> bool {
    match ip {
        [0 | 10 | 127, ..] => true,
        [100, b, ..] => (64..128).contains(&b),
        [169, 254, ..] => true,
        [172, b, ..] => (16..32).contains(&b),
        [192, 168, ..] => true,
        [a, ..] => a >= 224,
    }
}
