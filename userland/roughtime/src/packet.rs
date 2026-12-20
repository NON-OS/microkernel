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

//! The TCP framing of RFC 10049 section 5: "ROUGHTIM" as a
//! uint64, the length of the message as a uint32, then the message. A stream
//! may hold part of a packet or several, so `unframe` says how much it used.

extern crate alloc;

use alloc::vec::Vec;

pub const MAGIC: [u8; 8] = *b"ROUGHTIM";
const HEADER: usize = 12;

/// The longest message read. A response carries at most 32 path hashes
/// (section 5.2.4, 1024 bytes) besides its two signatures and certificate,
/// well under this; anything longer is refused rather than buffered.
pub const MAX_MESSAGE: usize = 4096;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PacketError {
    Magic,
    TooLong,
}

pub fn frame(message: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(HEADER + message.len());
    out.extend_from_slice(&MAGIC);
    out.extend_from_slice(&(message.len() as u32).to_le_bytes());
    out.extend_from_slice(message);
    out
}

/// The first packet in `buf` and the bytes it took, or none while it is
/// still arriving.
pub fn unframe(buf: &[u8]) -> Result<Option<(&[u8], usize)>, PacketError> {
    let seen = buf.len().min(MAGIC.len());
    if buf[..seen] != MAGIC[..seen] {
        return Err(PacketError::Magic);
    }
    let Some(len) = buf.get(8..HEADER) else { return Ok(None) };
    let len = u32::from_le_bytes([len[0], len[1], len[2], len[3]]) as usize;
    if len > MAX_MESSAGE {
        return Err(PacketError::TooLong);
    }
    Ok(buf.get(HEADER..HEADER + len).map(|m| (m, HEADER + len)))
}
