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

//! The body of an ACCEPT answer, from net.core and to a client alike: the
//! new connection handle, then the peer IPv4 address and its port, little
//! endian (NKA-2026-143). A reader that takes the handle alone reads the
//! first four bytes, as before; an answer of four bytes names no peer.

/// The IPv4 address and port of the far end of an accepted connection.
pub type Peer = ([u8; 4], u16);

/// The bytes of an ACCEPT answer for `handle` and its peer.
pub fn accept_body(handle: u32, ip: [u8; 4], port: u16) -> [u8; 10] {
    let mut out = [0u8; 10];
    out[..4].copy_from_slice(&handle.to_le_bytes());
    out[4..8].copy_from_slice(&ip);
    out[8..].copy_from_slice(&port.to_le_bytes());
    out
}

/// The handle and, when the answer carries one, the peer of an ACCEPT
/// answer body; None when it is shorter than a handle.
pub fn read_accept(body: &[u8]) -> Option<(u32, Option<Peer>)> {
    let handle = u32::from_le_bytes(body.get(..4)?.try_into().ok()?);
    let peer =
        body.get(4..10).map(|p| ([p[0], p[1], p[2], p[3]], u16::from_le_bytes([p[4], p[5]])));
    Some((handle, peer))
}
