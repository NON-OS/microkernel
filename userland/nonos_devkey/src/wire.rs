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
//! The two developer key ops. A request is the keyring header (seq u32,
//! op u16, a zero u16), the caller pid (u32), then the body; a reply is
//! seq u32, status i32, then on status 0 the body. Integers are little
//! endian. A frame short of its fields or with a byte past them is
//! refused.
//!
//! | op | request body | reply body |
//! |---|---|---|
//! | 60 DEV_KEY | none | public key, 32 bytes |
//! | 61 DEV_PUBLISH | proposal length u32, proposal | status EINPROGRESS: ticket u64 |
//! | 62 DEV_PUBLISH_DONE | ticket u64 | EINPROGRESS: ticket; 0: index length u32, sealed index |
//!
//! The keyring asks the person on the kernel strip when a publish comes,
//! and seals only once that ask is approved; the caller polls DONE.
//!
//! The serial of the index is the keyring own, never the caller.

pub const OP_DEV_KEY: u16 = 60;
pub const OP_DEV_PUBLISH: u16 = 61;
pub const OP_DEV_PUBLISH_DONE: u16 = 62;
pub const OPS: [u16; 3] = [OP_DEV_KEY, OP_DEV_PUBLISH, OP_DEV_PUBLISH_DONE];
/// The status of a reply whose ask still waits on the person.
pub const EINPROGRESS: i32 = -115;

pub const HDR_LEN: usize = 8;

fn pid_and_rest(payload: &[u8]) -> Option<(u32, &[u8])> {
    let pid = payload.get(..4)?;
    Some((u32::from_le_bytes([pid[0], pid[1], pid[2], pid[3]]), &payload[4..]))
}

/// The pid of a DEV_KEY request, whose body is empty.
pub fn parse_key(payload: &[u8]) -> Option<u32> {
    let (pid, rest) = pid_and_rest(payload)?;
    rest.is_empty().then_some(pid)
}

/// The pid and the proposal of a DEV_PUBLISH request.
pub fn parse_publish(payload: &[u8]) -> Option<(u32, &[u8])> {
    let (pid, rest) = pid_and_rest(payload)?;
    let (len, rest) = pid_and_rest(rest)?;
    (rest.len() == len as usize).then_some((pid, rest))
}

/// The pid and the ticket of a DEV_PUBLISH_DONE request.
pub fn parse_done(payload: &[u8]) -> Option<(u32, u64)> {
    let (pid, rest) = pid_and_rest(payload)?;
    let ticket: [u8; 8] = rest.try_into().ok()?;
    Some((pid, u64::from_le_bytes(ticket)))
}

/// The sealed reply body for `index`, or None past a u32 length.
pub fn put_index(index: &[u8]) -> Option<alloc::vec::Vec<u8>> {
    let len = u32::try_from(index.len()).ok()?;
    let mut out = alloc::vec::Vec::with_capacity(4 + index.len());
    out.extend_from_slice(&len.to_le_bytes());
    out.extend_from_slice(index);
    Some(out)
}
