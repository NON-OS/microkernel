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
//! Writing requests and replies onto the wire.

use crate::{HEADER, MAGIC, VERSION};

/// The reply to `op`/`rid` with `status` and `body`, into `out`; its length,
/// or None when it does not fit.
pub fn reply(out: &mut [u8], op: u16, rid: u32, status: i32, body: &[u8]) -> Option<usize> {
    let n = HEADER + 4 + body.len();
    let out = out.get_mut(..n)?;
    out[0..4].copy_from_slice(&MAGIC.to_le_bytes());
    out[4..6].copy_from_slice(&VERSION.to_le_bytes());
    out[6..8].copy_from_slice(&op.to_le_bytes());
    out[8..12].copy_from_slice(&rid.to_le_bytes());
    out[12..16].copy_from_slice(&u32::try_from(4 + body.len()).ok()?.to_le_bytes());
    out[16..20].copy_from_slice(&status.to_le_bytes());
    out[20..].copy_from_slice(body);
    Some(n)
}

/// A request for `op` with `rid` and `body`, into `out`; its length, or None
/// when it does not fit.
pub fn request(out: &mut [u8], op: u16, rid: u32, body: &[u8]) -> Option<usize> {
    let n = HEADER + body.len();
    let out = out.get_mut(..n)?;
    out[0..4].copy_from_slice(&MAGIC.to_le_bytes());
    out[4..6].copy_from_slice(&VERSION.to_le_bytes());
    out[6..8].copy_from_slice(&op.to_le_bytes());
    out[8..12].copy_from_slice(&rid.to_le_bytes());
    out[12..16].copy_from_slice(&u32::try_from(body.len()).ok()?.to_le_bytes());
    out[16..].copy_from_slice(body);
    Some(n)
}
