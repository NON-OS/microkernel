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

//! `parse`: checks a net.dns request 20-byte header (magic, version 1, payload
//! length); `refused` recovers op and request id so a bad request is answered.

use crate::protocol::{E_BAD_LEN, E_BAD_MAGIC, E_BAD_VERSION, MAGIC};

pub const HDR_LEN: usize = 20;

#[derive(Clone, Copy)]
pub struct Request {
    pub op: u16,
    pub request_id: u32,
}

pub fn parse(buf: &[u8]) -> Result<(Request, &[u8]), u16> {
    if buf.len() < HDR_LEN {
        return Err(E_BAD_LEN);
    }
    if le32(buf, 0) != MAGIC {
        return Err(E_BAD_MAGIC);
    }
    if le16(buf, 4) != 1 {
        return Err(E_BAD_VERSION);
    }
    let op = le16(buf, 6);
    let request_id = le32(buf, 12);
    let payload_len = le32(buf, 16) as usize;
    let want = HDR_LEN.checked_add(payload_len).ok_or(E_BAD_LEN)?;
    if buf.len() < want {
        return Err(E_BAD_LEN);
    }
    Ok((Request { op, request_id }, &buf[HDR_LEN..want]))
}

/// The request a frame `parse` refused is answered under: the op and request
/// id it names, or zeros when it is too short to name them. Its caller is
/// blocked in its call until a reply comes, so a refusal is answered too.
pub fn refused(buf: &[u8]) -> Request {
    if buf.len() < HDR_LEN {
        return Request { op: 0, request_id: 0 };
    }
    Request { op: le16(buf, 6), request_id: le32(buf, 12) }
}

fn le16(buf: &[u8], off: usize) -> u16 {
    u16::from_le_bytes([buf[off], buf[off + 1]])
}

fn le32(buf: &[u8], off: usize) -> u32 {
    u32::from_le_bytes([buf[off], buf[off + 1], buf[off + 2], buf[off + 3]])
}
