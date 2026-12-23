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

use super::header::{Request, HDR_LEN, MAGIC, VERSION};
use super::limits::MAX_REQUEST_PAYLOAD_LEN;

pub fn decode_request(buf: &[u8]) -> Option<Request> {
    if buf.len() < HDR_LEN {
        return None;
    }
    let magic = u32::from_le_bytes(buf[0..4].try_into().ok()?);
    if magic != MAGIC {
        return None;
    }
    let version = u16::from_le_bytes(buf[4..6].try_into().ok()?);
    if version != VERSION {
        return None;
    }
    let op = u16::from_le_bytes(buf[6..8].try_into().ok()?);
    let flags = u16::from_le_bytes(buf[8..10].try_into().ok()?);
    let request_id = u32::from_le_bytes(buf[12..16].try_into().ok()?);
    let payload_len = u32::from_le_bytes(buf[16..20].try_into().ok()?);
    Some(Request { op, flags, request_id, payload_len })
}

/// The body of the request `req` read from `buf`, the bytes it came in: the
/// bytes after the header, only when the header names exactly them and no
/// more than any request carries.
pub fn request_body<'a>(req: &Request, buf: &'a [u8]) -> Option<&'a [u8]> {
    let len = req.payload_len as usize;
    (HDR_LEN + len == buf.len() && len <= MAX_REQUEST_PAYLOAD_LEN).then(|| &buf[HDR_LEN..])
}
