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

// Build a request frame: the fixed header (magic, version, op, flags,
// reserved, request id, body length) followed by the operation body.

use super::consts::{BODY_OFF, MAGIC, STATUS_OFF};
use crate::vec::Vec;

/// Encode an operation, its request flags and its payload in a VFS request
/// frame.
pub(crate) fn frame(op: u16, flags: u16, body: &[u8]) -> Vec<u8> {
    let mut f = Vec::with_capacity(STATUS_OFF + body.len());
    f.extend_from_slice(&MAGIC.to_le_bytes());
    f.extend_from_slice(&1u16.to_le_bytes());
    f.extend_from_slice(&op.to_le_bytes());
    f.extend_from_slice(&flags.to_le_bytes());
    f.extend_from_slice(&0u16.to_le_bytes());
    f.extend_from_slice(&0u32.to_le_bytes());
    f.extend_from_slice(&(body.len() as u32).to_le_bytes());
    f.extend_from_slice(body);
    f
}

/// Read the status only if the reply matches the request and its declared length.
pub(super) fn reply_status(request: &[u8], reply: &[u8]) -> Option<i32> {
    const LENGTH_AT: usize = 16;
    let identity = request.get(..LENGTH_AT)?;
    if reply.get(..LENGTH_AT)? != identity {
        return None;
    }
    let declared = u32::from_le_bytes(reply.get(LENGTH_AT..STATUS_OFF)?.try_into().ok()?);
    if reply.len().checked_sub(STATUS_OFF)? != usize::try_from(declared).ok()? {
        return None;
    }
    Some(i32::from_le_bytes(reply.get(STATUS_OFF..BODY_OFF)?.try_into().ok()?))
}
