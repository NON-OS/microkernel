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

//! A request off the wire: the header held to its magic, version and length,
//! and the body it names.

use crate::protocol::header::{Request, HDR_LEN, MAGIC, VERSION};

/// The bytes a receive that returned `n` left in `rx`: never past the
/// buffer, whatever the count says, and none for a failed receive.
pub fn received(rx: &[u8], n: i64) -> &[u8] {
    &rx[..usize::try_from(n).unwrap_or(0).min(rx.len())]
}

pub fn parse(buf: &[u8]) -> Option<(Request, &[u8])> {
    if buf.len() < HDR_LEN {
        return None;
    }
    if u32::from_le_bytes(buf[0..4].try_into().ok()?) != MAGIC {
        return None;
    }
    if u16::from_le_bytes(buf[4..6].try_into().ok()?) != VERSION {
        return None;
    }
    let op = u16::from_le_bytes(buf[6..8].try_into().ok()?);
    let request_id = u64::from_le_bytes(buf[8..16].try_into().ok()?);
    let len = u32::from_le_bytes(buf[16..20].try_into().ok()?) as usize;
    if HDR_LEN + len > buf.len() {
        return None;
    }
    Some((Request { op, request_id }, &buf[HDR_LEN..HDR_LEN + len]))
}

/// The request a frame `parse` refused is answered under: the op and request
/// id it names, or zeros when it is too short to name them. Its caller is
/// blocked in its call until a reply comes, so a refusal is answered too.
pub fn refused(buf: &[u8]) -> Request {
    let Some(h) = buf.first_chunk::<HDR_LEN>() else {
        return Request { op: 0, request_id: 0 };
    };
    Request {
        op: u16::from_le_bytes([h[6], h[7]]),
        request_id: u64::from_le_bytes([h[8], h[9], h[10], h[11], h[12], h[13], h[14], h[15]]),
    }
}
