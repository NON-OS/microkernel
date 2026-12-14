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

use super::wire::{
    EINPROGRESS, OP_DEV_KEY, OP_DEV_PUBLISH, OP_DEV_PUBLISH_DONE, OP_DEV_PUBLISH_WITHDRAW,
};

pub const EINVAL: i32 = -22;

pub(crate) fn header(seq: u32, op: u16, pid: u32) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(&seq.to_le_bytes());
    out.extend_from_slice(&op.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&pid.to_le_bytes());
    out
}

pub(crate) fn sized(seq: u32, op: u16, pid: u32, body: &[u8]) -> Option<Vec<u8>> {
    let len = u32::try_from(body.len()).ok()?;
    let mut out = header(seq, op, pid);
    out.extend_from_slice(&len.to_le_bytes());
    out.extend_from_slice(body);
    Some(out)
}

fn ticketed(seq: u32, op: u16, pid: u32, ticket: u64) -> Vec<u8> {
    let mut out = header(seq, op, pid);
    out.extend_from_slice(&ticket.to_le_bytes());
    out
}

/// The DEV_KEY request for the key of `app`, or None for a name past a u32
/// length.
pub fn key_request(seq: u32, pid: u32, app: &[u8]) -> Option<Vec<u8>> {
    sized(seq, OP_DEV_KEY, pid, app)
}

/// The DEV_PUBLISH request, or None for a proposal past a u32 length.
pub fn publish_request(seq: u32, pid: u32, proposal: &[u8]) -> Option<Vec<u8>> {
    sized(seq, OP_DEV_PUBLISH, pid, proposal)
}

/// The DEV_PUBLISH_DONE request: is `ticket` answered yet.
pub fn done_request(seq: u32, pid: u32, ticket: u64) -> Vec<u8> {
    ticketed(seq, OP_DEV_PUBLISH_DONE, pid, ticket)
}

/// The DEV_PUBLISH_WITHDRAW request: the ask of `ticket` taken back.
pub fn withdraw_request(seq: u32, pid: u32, ticket: u64) -> Vec<u8> {
    ticketed(seq, OP_DEV_PUBLISH_WITHDRAW, pid, ticket)
}

/// How a publish stands: waiting on the person, or sealed.
#[derive(Debug, PartialEq, Eq)]
pub enum Answer {
    Pending(u64),
    Sealed(Vec<u8>),
}

/// The body of the reply to `seq`, or its status.
pub(crate) fn body(reply: &[u8], seq: u32) -> Result<&[u8], i32> {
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

/// Whether the keyring took the ask back: Ok, or its status.
pub fn withdrawn(reply: &[u8], seq: u32) -> Result<(), i32> {
    body(reply, seq)?.is_empty().then_some(()).ok_or(EINVAL)
}

/// The developer public key the keyring answered.
pub fn key(reply: &[u8], seq: u32) -> Result<[u8; 32], i32> {
    body(reply, seq)?.try_into().map_err(|_| EINVAL)
}

/// The answer to a publish or to a poll of it: the ticket while the person
/// has not answered, the sealed index once they approved, else the status.
pub fn answer(reply: &[u8], seq: u32) -> Result<Answer, i32> {
    let status = reply.get(4..8).map(|s| i32::from_le_bytes([s[0], s[1], s[2], s[3]]));
    if status == Some(EINPROGRESS) && reply.get(..4) == Some(&seq.to_le_bytes()[..]) {
        let ticket: [u8; 8] = reply[8..].try_into().map_err(|_| EINVAL)?;
        return Ok(Answer::Pending(u64::from_le_bytes(ticket)));
    }
    let b = body(reply, seq)?;
    let len = b.get(..4).ok_or(EINVAL)?;
    let len = u32::from_le_bytes([len[0], len[1], len[2], len[3]]) as usize;
    let index = &b[4..];
    (index.len() == len && len > 0).then(|| Answer::Sealed(index.to_vec())).ok_or(EINVAL)
}
