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
//! What a Terminal sends the keyring and reads back. A reply for another
//! request, cut short or with bytes past its body, is EINVAL.

use alloc::vec::Vec;

use super::wire::{OP_DEV_KEY, OP_DEV_PUBLISH};

pub const EINVAL: i32 = -22;

fn header(seq: u32, op: u16, pid: u32) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(&seq.to_le_bytes());
    out.extend_from_slice(&op.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&pid.to_le_bytes());
    out
}

pub fn key_request(seq: u32, pid: u32) -> Vec<u8> {
    header(seq, OP_DEV_KEY, pid)
}

/// The DEV_PUBLISH request, or None for a proposal past a u32 length.
pub fn publish_request(seq: u32, pid: u32, proposal: &[u8]) -> Option<Vec<u8>> {
    let len = u32::try_from(proposal.len()).ok()?;
    let mut out = header(seq, OP_DEV_PUBLISH, pid);
    out.extend_from_slice(&len.to_le_bytes());
    out.extend_from_slice(proposal);
    Some(out)
}

/// The body of the reply to `seq`, or its status.
fn body(reply: &[u8], seq: u32) -> Result<&[u8], i32> {
    let head = reply.get(..8).ok_or(EINVAL)?;
    let got = u32::from_le_bytes([head[0], head[1], head[2], head[3]]);
    let status = i32::from_le_bytes([head[4], head[5], head[6], head[7]]);
    if got != seq {
        return Err(EINVAL);
    }
    match status {
        0 => Ok(&reply[8..]),
        s if s < 0 => Err(s),
        _ => Err(EINVAL),
    }
}

/// The developer public key the keyring answered.
pub fn key(reply: &[u8], seq: u32) -> Result<[u8; 32], i32> {
    body(reply, seq)?.try_into().map_err(|_| EINVAL)
}

/// The sealed index the keyring answered a publish with.
pub fn published(reply: &[u8], seq: u32) -> Result<Vec<u8>, i32> {
    let b = body(reply, seq)?;
    let len = b.get(..4).ok_or(EINVAL)?;
    let len = u32::from_le_bytes([len[0], len[1], len[2], len[3]]) as usize;
    let index = &b[4..];
    (index.len() == len && len > 0).then(|| index.to_vec()).ok_or(EINVAL)
}
