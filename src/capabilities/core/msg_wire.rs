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

//! The wire form of an IPC message: up to `MSG_BYTES` bytes from a caller
//! become the eight little-endian words of `ipc::Msg`, and a received
//! message goes back as those bytes. Pure, so the host tests hold the
//! encoding the system call layer uses on bytes it copied from user
//! memory; the copying itself is the system call layer, not this file.

use super::ipc::{Msg, MSG_WORDS};

/// Bytes a message carries.
pub const MSG_BYTES: usize = MSG_WORDS * 8;

/// `bytes` as a message, or None past `MSG_BYTES`. Bytes past the length
/// read as zero, so no word holds anything the caller did not send.
pub fn decode(bytes: &[u8]) -> Option<Msg> {
    if bytes.len() > MSG_BYTES {
        return None;
    }
    let mut full = [0u8; MSG_BYTES];
    full[..bytes.len()].copy_from_slice(bytes);
    let mut msg = Msg { words: [0; MSG_WORDS], len: bytes.len() as u8 };
    for (w, c) in msg.words.iter_mut().zip(full.chunks_exact(8)) {
        let mut b = [0u8; 8];
        b.copy_from_slice(c);
        *w = u64::from_le_bytes(b);
    }
    Some(msg)
}

/// The bytes of `msg` and its length, never past `MSG_BYTES` whatever its
/// length field says.
pub fn encode(msg: &Msg) -> ([u8; MSG_BYTES], usize) {
    let mut bytes = [0u8; MSG_BYTES];
    for (c, w) in bytes.chunks_exact_mut(8).zip(msg.words.iter()) {
        c.copy_from_slice(&w.to_le_bytes());
    }
    (bytes, (msg.len as usize).min(MSG_BYTES))
}
