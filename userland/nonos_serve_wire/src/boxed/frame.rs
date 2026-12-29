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

use super::{BOX_HEADER, BOX_MAGIC, BOX_MAX_BODY, FILE_PUT, KEEP};

/// A box frame read: its op, its status and its body.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BoxFrame<'a> {
    pub op: u8,
    pub status: u8,
    pub body: &'a [u8],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoxRefused {
    Short,
    Magic,
    Op,
    Len,
}

/// Whether `frame` begins as a box frame does; anything else on the inbox
/// is SERVE_ONE's.
pub fn is_box(frame: &[u8]) -> bool {
    frame.get(..4) == Some(&BOX_MAGIC[..])
}

pub fn box_decode(frame: &[u8]) -> Result<BoxFrame<'_>, BoxRefused> {
    let head = frame.get(..BOX_HEADER).ok_or(BoxRefused::Short)?;
    if head[..4] != BOX_MAGIC {
        return Err(BoxRefused::Magic);
    }
    if !(FILE_PUT..=KEEP).contains(&head[4]) {
        return Err(BoxRefused::Op);
    }
    let len = u32::from_le_bytes([head[8], head[9], head[10], head[11]]) as usize;
    let body = &frame[BOX_HEADER..];
    if head[6..8] != [0, 0] || len > BOX_MAX_BODY || body.len() != len {
        return Err(BoxRefused::Len);
    }
    Ok(BoxFrame { op: head[4], status: head[5], body })
}

/// Write the frame of `op`, `status` and `body` into `out`; its length, or
/// None when the body is too long or `out` too short.
pub fn box_put(out: &mut [u8], op: u8, status: u8, body: &[u8]) -> Option<usize> {
    let n = BOX_HEADER + body.len();
    if body.len() > BOX_MAX_BODY || out.len() < n || !(FILE_PUT..=KEEP).contains(&op) {
        return None;
    }
    out[..4].copy_from_slice(&BOX_MAGIC);
    out[4] = op;
    out[5] = status;
    out[6..8].copy_from_slice(&[0, 0]);
    out[8..12].copy_from_slice(&(body.len() as u32).to_le_bytes());
    out[BOX_HEADER..n].copy_from_slice(body);
    Some(n)
}
