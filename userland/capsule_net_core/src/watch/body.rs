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
//! The bodies of WATCH, UNWATCH and ARM on net.tcp and net.udp, read
//! strictly: short is refused, and so is a pad byte that is not zero, so
//! the layout can grow later without an old reader misreading a new body.
//!
//! ```text
//! net.tcp WATCH    handle u32, interest u8, pad [u8; 3], token u64   (16)
//! net.udp WATCH    port u16, interest u8, pad u8, token u64          (12)
//! net.tcp UNWATCH  handle u32                                        (4)
//! net.udp UNWATCH  port u16                                          (2)
//! ARM (either)     seq u64                                           (8)
//! ```
//!
//! The WATCH reply is one byte, the level now; the ARM reply is a doorbell
//! (watch/doorbell.rs) under seq 0, carrying what the caller has yet to be
//! told.

/// A WATCH on net.tcp: the handle, the interest and the token.
pub fn watch_tcp(body: &[u8]) -> Option<(u32, u8, u64)> {
    let b = body.get(..16)?;
    if b[5..8] != [0, 0, 0] {
        return None;
    }
    Some((le32(b, 0), b[4], le64(b, 8)))
}

/// A WATCH on net.udp: the port, the interest and the token.
pub fn watch_udp(body: &[u8]) -> Option<(u16, u8, u64)> {
    let b = body.get(..12)?;
    if b[3] != 0 {
        return None;
    }
    Some((u16::from_le_bytes([b[0], b[1]]), b[2], le64(b, 4)))
}

/// An UNWATCH on net.tcp: the handle.
pub fn unwatch_tcp(body: &[u8]) -> Option<u32> {
    body.get(..4).map(|b| le32(b, 0))
}

/// An UNWATCH on net.udp: the port.
pub fn unwatch_udp(body: &[u8]) -> Option<u16> {
    body.get(..2).map(|b| u16::from_le_bytes([b[0], b[1]]))
}

/// An ARM: the seq of the doorbell it acknowledges, 0 for none.
pub fn arm(body: &[u8]) -> Option<u64> {
    body.get(..8).map(|b| le64(b, 0))
}

fn le32(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]])
}

fn le64(b: &[u8], at: usize) -> u64 {
    let mut x = [0u8; 8];
    x.copy_from_slice(&b[at..at + 8]);
    u64::from_le_bytes(x)
}
