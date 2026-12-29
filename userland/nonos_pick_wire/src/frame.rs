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

use alloc::vec::Vec;

use super::{ASK_OPEN, LAST_OP, PICK_HEADER, PICK_MAGIC, PICK_MAX_BODY};

/// A pick frame read: its op, its status and its body.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PickFrame<'a> {
    pub op: u8,
    pub status: u8,
    pub body: &'a [u8],
}

/// Whether `frame` begins as a pick frame does.
pub fn is_pick(frame: &[u8]) -> bool {
    frame.get(..4) == Some(&PICK_MAGIC[..])
}

/// The frame `bytes` holds, or None when it is not whole and exact: a
/// short header, another magic, an unknown op, a reserved field set, a body
/// past the bound or a `len` that is not the body.
pub fn pick_decode(bytes: &[u8]) -> Option<PickFrame<'_>> {
    let head = bytes.get(..PICK_HEADER)?;
    let len = u32::from_le_bytes([head[8], head[9], head[10], head[11]]) as usize;
    let body = &bytes[PICK_HEADER..];
    let ok = head[..4] == PICK_MAGIC
        && (ASK_OPEN..=LAST_OP).contains(&head[4])
        && head[6..8] == [0, 0]
        && len <= PICK_MAX_BODY
        && body.len() == len;
    ok.then_some(PickFrame { op: head[4], status: head[5], body })
}

/// The frame of `op`, `status` and `body`, or None when the body is
/// too long or the op unknown.
pub fn pick_frame(op: u8, status: u8, body: &[u8]) -> Option<Vec<u8>> {
    if body.len() > PICK_MAX_BODY || !(ASK_OPEN..=LAST_OP).contains(&op) {
        return None;
    }
    let mut out = Vec::with_capacity(PICK_HEADER + body.len());
    out.extend_from_slice(&PICK_MAGIC);
    out.extend_from_slice(&[op, status, 0, 0]);
    out.extend_from_slice(&(body.len() as u32).to_le_bytes());
    out.extend_from_slice(body);
    Some(out)
}
