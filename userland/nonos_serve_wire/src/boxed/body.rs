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

use super::{BOX_MAX_BODY, GET_MAX, KEEP_FORGET, NAME_MAX};

/// Whether `name` is one the files folder takes: 1 to NAME_MAX bytes, no
/// '/', not "." or "..", no leading '.', no control byte.
pub fn name_ok(name: &[u8]) -> bool {
    !name.is_empty()
        && name.len() <= NAME_MAX
        && name[0] != b'.'
        && !name.iter().any(|&b| b == b'/' || b < 0x20 || b == 0x7f)
}

fn u64_at(b: &[u8], at: usize) -> Option<u64> {
    Some(u64::from_le_bytes(b.get(at..at + 8)?.try_into().ok()?))
}

fn u32_at(b: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(b.get(at..at + 4)?.try_into().ok()?))
}

/// A name as `name_len u8 | name` at `at`: the name and what follows it.
fn named(b: &[u8], at: usize) -> Option<(&[u8], &[u8])> {
    let n = *b.get(at)? as usize;
    let name = b.get(at + 1..at + 1 + n)?;
    Some((name, &b[at + 1 + n..]))
}

fn put_name(out: &mut [u8], at: usize, name: &[u8]) -> Option<usize> {
    let n = u8::try_from(name.len()).ok()?;
    *out.get_mut(at)? = n;
    out.get_mut(at + 1..at + 1 + name.len())?.copy_from_slice(name);
    Some(at + 1 + name.len())
}

/// FILE_PUT's request, read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Put<'a> {
    pub offset: u64,
    pub total: u64,
    pub name: &'a [u8],
    pub chunk: &'a [u8],
}

impl Put<'_> {
    /// Whether this chunk ends the file.
    pub fn last(&self) -> bool {
        self.offset.checked_add(self.chunk.len() as u64) == Some(self.total)
    }
}

/// A FILE_PUT body: a chunk that runs past `total` does not read.
pub fn put_of(b: &[u8]) -> Option<Put<'_>> {
    let (offset, total) = (u64_at(b, 0)?, u64_at(b, 8)?);
    let (name, chunk) = named(b, 16)?;
    let end = offset.checked_add(chunk.len() as u64)?;
    (end <= total).then_some(Put { offset, total, name, chunk })
}

pub fn put_body(out: &mut [u8], p: &Put<'_>) -> Option<usize> {
    out.get_mut(..8)?.copy_from_slice(&p.offset.to_le_bytes());
    out.get_mut(8..16)?.copy_from_slice(&p.total.to_le_bytes());
    let at = put_name(out, 16, p.name)?;
    let n = at + p.chunk.len();
    if n > BOX_MAX_BODY {
        return None;
    }
    out.get_mut(at..n)?.copy_from_slice(p.chunk);
    Some(n)
}

/// FILE_GET's request: offset, how much (at most GET_MAX), name.
pub fn get_of(b: &[u8]) -> Option<(u64, usize, &[u8])> {
    let (offset, max) = (u64_at(b, 0)?, u32_at(b, 8)? as usize);
    let (name, rest) = named(b, 12)?;
    rest.is_empty().then_some((offset, max.min(GET_MAX), name))
}

pub fn get_body(out: &mut [u8], offset: u64, max: u32, name: &[u8]) -> Option<usize> {
    out.get_mut(..8)?.copy_from_slice(&offset.to_le_bytes());
    out.get_mut(8..12)?.copy_from_slice(&max.to_le_bytes());
    put_name(out, 12, name)
}

/// FILE_DROP's request: the name alone.
pub fn drop_of(b: &[u8]) -> Option<&[u8]> {
    let (name, rest) = named(b, 0)?;
    rest.is_empty().then_some(name)
}

pub fn drop_body(out: &mut [u8], name: &[u8]) -> Option<usize> {
    put_name(out, 0, name)
}

/// KEEP's request: what to do.
pub fn keep_of(b: &[u8]) -> Option<u8> {
    match b {
        [what] if *what <= KEEP_FORGET => Some(*what),
        _ => None,
    }
}

/// FILE_ROOM's reply.
pub fn room_body(used: u64, quota: u64) -> [u8; 16] {
    let mut out = [0u8; 16];
    out[..8].copy_from_slice(&used.to_le_bytes());
    out[8..].copy_from_slice(&quota.to_le_bytes());
    out
}

pub fn room_of(b: &[u8]) -> Option<(u64, u64)> {
    (b.len() == 16).then(|| Some((u64_at(b, 0)?, u64_at(b, 8)?))).flatten()
}

/// FILE_GET's reply head: the file's whole length, before its bytes.
pub fn got_of(b: &[u8]) -> Option<(u64, &[u8])> {
    Some((u64_at(b, 0)?, b.get(8..)?))
}

/// KEEP's reply.
pub fn keep_reply_of(b: &[u8]) -> Option<(u8, u8)> {
    match b {
        [kept, saved] => Some((*kept, *saved)),
        _ => None,
    }
}
