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

//! The bodies of the pick ops, made and read exactly: a body with bytes
//! left over, or short of its fields, does not read.

use alloc::vec::Vec;

use super::{kept_path, plain_name, CHOSEN, CHUNK_MAX, KEPT, WAITING};

fn u64_at(b: &[u8], at: usize) -> Option<u64> {
    Some(u64::from_le_bytes(b.get(at..at + 8)?.try_into().ok()?))
}

pub fn ask_open_body(max: u64) -> Vec<u8> {
    max.to_le_bytes().to_vec()
}

/// The most bytes the asker takes.
pub fn ask_open_of(body: &[u8]) -> Option<u64> {
    (body.len() == 8).then(|| u64_at(body, 0)).flatten()
}

/// `total` and the suggested name, or None when the name is not plain.
pub fn ask_save_body(total: u64, name: &str) -> Option<Vec<u8>> {
    let name = plain_name(name.as_bytes())?;
    let mut b = total.to_le_bytes().to_vec();
    b.push(name.len() as u8);
    b.extend_from_slice(name.as_bytes());
    Some(b)
}

/// The size to save and the suggested name, as sent: the name is held to
/// the plain rule by the desk, which answers `E_NAME` for one that is not.
pub fn ask_save_of(body: &[u8]) -> Option<(u64, &[u8])> {
    let total = u64_at(body, 0)?;
    let n = usize::from(*body.get(8)?);
    let name = body.get(9..9 + n)?;
    (body.len() == 9 + n).then_some((total, name))
}

/// `STATE`'s reply: waiting, or chosen with the size and plain name.
pub fn ask_keep_body(path: &str) -> Option<Vec<u8>> {
    kept_path(path.as_bytes()).map(|p| p.as_bytes().to_vec())
}

pub fn ask_keep_of(body: &[u8]) -> Option<&str> {
    kept_path(body)
}

/// The state a keep ask ends in once Files kept the file.
pub fn kept_body() -> Vec<u8> {
    alloc::vec![KEPT]
}

pub fn kept_of(body: &[u8]) -> bool {
    body == [KEPT]
}

pub fn state_body(chosen: Option<(u64, &str)>) -> Vec<u8> {
    match chosen {
        None => alloc::vec![WAITING],
        Some((size, name)) => {
            let mut b = alloc::vec![CHOSEN];
            b.extend_from_slice(&size.to_le_bytes());
            b.push(name.len() as u8);
            b.extend_from_slice(name.as_bytes());
            b
        }
    }
}

/// What `STATE` said: None when it did not read, `Some(None)` while the
/// person has not chosen, else the size and the plain name.
pub fn state_of(body: &[u8]) -> Option<Option<(u64, &str)>> {
    match *body.first()? {
        WAITING if body.len() == 1 => Some(None),
        CHOSEN => {
            let size = u64_at(body, 1)?;
            let n = usize::from(*body.get(9)?);
            let name = body.get(10..10 + n)?;
            if body.len() != 10 + n {
                return None;
            }
            Some(Some((size, plain_name(name)?)))
        }
        _ => None,
    }
}

pub fn read_body(offset: u64, max: u32) -> Vec<u8> {
    let mut b = offset.to_le_bytes().to_vec();
    b.extend_from_slice(&max.to_le_bytes());
    b
}

/// The offset and the most bytes asked, held to `CHUNK_MAX`.
pub fn read_of(body: &[u8]) -> Option<(u64, usize)> {
    if body.len() != 12 {
        return None;
    }
    let max = u32::from_le_bytes(body[8..12].try_into().ok()?) as usize;
    Some((u64_at(body, 0)?, max.min(CHUNK_MAX)))
}

/// A write of `chunk` at `offset`, or None for a chunk past `CHUNK_MAX`.
pub fn write_body(offset: u64, chunk: &[u8]) -> Option<Vec<u8>> {
    if chunk.len() > CHUNK_MAX {
        return None;
    }
    let mut b = offset.to_le_bytes().to_vec();
    b.extend_from_slice(chunk);
    Some(b)
}

pub fn write_of(body: &[u8]) -> Option<(u64, &[u8])> {
    let chunk = body.get(8..)?;
    (chunk.len() <= CHUNK_MAX).then(|| Some((u64_at(body, 0)?, chunk))).flatten()
}

pub fn written_body(n: u64) -> Vec<u8> {
    n.to_le_bytes().to_vec()
}

pub fn written_of(body: &[u8]) -> Option<u64> {
    (body.len() == 8).then(|| u64_at(body, 0)).flatten()
}
