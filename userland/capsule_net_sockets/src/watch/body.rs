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
//! The bodies of WATCH, UNWATCH and ARM as a client sends them, read
//! strictly: short is refused, and so is a pad byte that is not zero.
//!
//! ```text
//! WATCH    handle u32, interest u8, pad [u8; 3], token u64, waiter u32  (20)
//! UNWATCH  handle u32                                                  (4)
//! ARM      seq u64                                                     (8)
//! ```
//!
//! WATCH answers one byte, the socket's level now (the bits a doorbell
//! carries: 1 readable, 2 writable, 4 hung up, 8 failed). ARM, sent by the
//! waiter thread itself, answers a doorbell under seq 0 (doorbell.rs) with
//! everything that thread has yet to be told.

/// A WATCH: the handle, the interest, the token and the waiter thread.
pub fn watch(body: &[u8]) -> Option<(u32, u8, u64, u32)> {
    let b = body.get(..20)?;
    if b[5..8] != [0, 0, 0] {
        return None;
    }
    let mut token = [0u8; 8];
    token.copy_from_slice(&b[8..16]);
    Some((le32(b, 0), b[4], u64::from_le_bytes(token), le32(b, 16)))
}

/// An UNWATCH: the handle.
pub fn unwatch(body: &[u8]) -> Option<u32> {
    body.get(..4).map(|b| le32(b, 0))
}

/// An ARM: the seq of the doorbell it acknowledges, 0 for none.
pub fn arm(body: &[u8]) -> Option<u64> {
    let mut seq = [0u8; 8];
    seq.copy_from_slice(body.get(..8)?);
    Some(u64::from_le_bytes(seq))
}

fn le32(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]])
}
