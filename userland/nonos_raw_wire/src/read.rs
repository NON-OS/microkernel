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
//! Reading requests and replies off the wire.

use crate::{HEADER, MAGIC, MAX_REQUEST, VERSION};

/// A request read off the wire.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Request<'a> {
    pub op: u16,
    pub rid: u32,
    pub body: &'a [u8],
}

fn u16_at(b: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(b.get(at..at + 2)?.try_into().ok()?))
}

pub fn u32_at(b: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(b.get(at..at + 4)?.try_into().ok()?))
}

/// A whole request: the right magic and version, and exactly the body its
/// header says, no more and no less.
pub fn parse(buf: &[u8]) -> Option<Request<'_>> {
    if buf.len() > MAX_REQUEST || u32_at(buf, 0)? != MAGIC || u16_at(buf, 4)? != VERSION {
        return None;
    }
    let len = usize::try_from(u32_at(buf, 12)?).ok()?;
    let body = buf.get(HEADER..)?;
    (body.len() == len).then_some(Request { op: u16_at(buf, 6)?, rid: u32_at(buf, 8)?, body })
}

/// A reply's status and body, when it is a whole reply to `op`/`rid`.
pub fn answer(buf: &[u8], op: u16, rid: u32) -> Option<(i32, &[u8])> {
    if u32_at(buf, 0)? != MAGIC
        || buf.get(4..6)? != VERSION.to_le_bytes()
        || buf.get(6..8)? != op.to_le_bytes()
    {
        return None;
    }
    let len = usize::try_from(u32_at(buf, 12)?).ok()?;
    if u32_at(buf, 8)? != rid || len < 4 || buf.len() != HEADER + len {
        return None;
    }
    Some((i32::from_le_bytes(buf.get(16..20)?.try_into().ok()?), &buf[20..]))
}
