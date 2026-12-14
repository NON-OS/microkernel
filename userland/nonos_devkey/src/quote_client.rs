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

//! The Terminal side of DEV_QUOTE and DEV_QUOTED (ADR 0003): the requests
//! and the reading of their replies.

use alloc::vec::Vec;

use super::client::{body, header, key, sized, EINVAL};
use super::quote_wire::Quote;
use super::wire::{OP_DEV_QUOTE, OP_DEV_QUOTED};

/// The DEV_QUOTE request, or None for a field past a u32 length.
pub fn quote_request(seq: u32, pid: u32, q: &Quote<'_>) -> Option<Vec<u8>> {
    let mut out = sized(seq, OP_DEV_QUOTE, pid, q.app)?;
    out.extend_from_slice(&q.caps.to_le_bytes());
    for field in [q.receipt, q.trailer] {
        out.extend_from_slice(&u32::try_from(field.len()).ok()?.to_le_bytes());
        out.extend_from_slice(field);
    }
    Some(out)
}

/// The DEV_QUOTED request: the receipt of an approved publish, once.
pub fn quoted_request(seq: u32, pid: u32) -> Vec<u8> {
    header(seq, OP_DEV_QUOTED, pid)
}

/// The hash of the quoted receipt the keyring kept, or its status.
pub fn quote_hash(reply: &[u8], seq: u32) -> Result<[u8; 32], i32> {
    key(reply, seq)
}

/// The quoted receipt handed out after the approval, or its status.
pub fn quoted(reply: &[u8], seq: u32) -> Result<Vec<u8>, i32> {
    let b = body(reply, seq)?;
    let len = b.get(..4).ok_or(EINVAL)?;
    let len = u32::from_le_bytes([len[0], len[1], len[2], len[3]]) as usize;
    (b.len() == 4 + len && len > 0).then(|| b[4..].to_vec()).ok_or(EINVAL)
}
