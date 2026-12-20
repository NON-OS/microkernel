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

//! The CTAP versions in an authenticatorGetInfo answer (CTAP 2.1 section
//! 6.4): a status byte, then a map whose key 1 is an array of text
//! strings. The whole map is bounded (cbor::item_len) before any field of
//! it is read; nothing else in the answer is kept.

use crate::cbor::{head, item_len};

/// The versions kept from one answer; a key names three or four.
pub const MAX_VERSIONS: usize = 8;

/// Text strings borrowed from the answer, the first `n` of `list`.
pub struct Versions<'a> {
    pub list: [&'a [u8]; MAX_VERSIONS],
    pub n: usize,
}

/// The versions `answer` names; empty when it names none, None when it is
/// a failure status or not the shape GetInfo answers in.
pub fn versions(answer: &[u8]) -> Option<Versions<'_>> {
    let (&status, map) = answer.split_first()?;
    let h = head(map)?;
    if status != 0 || h.major != 5 {
        return None;
    }
    let map = map.get(..item_len(map, 0)?)?;
    let mut at = h.len;
    for _ in 0..h.arg {
        let key = head(map.get(at..)?)?;
        let value = at + item_len(map.get(at..)?, 1)?;
        let end = value + item_len(map.get(value..)?, 1)?;
        if key.major == 0 && key.arg == 1 {
            return texts(map.get(value..end)?);
        }
        at = end;
    }
    Some(Versions { list: [&[]; MAX_VERSIONS], n: 0 })
}

/// The text strings of the array `b`, which the map's bound already holds.
fn texts(b: &[u8]) -> Option<Versions<'_>> {
    let h = head(b)?;
    if h.major != 4 {
        return None;
    }
    let mut out = Versions { list: [&[]; MAX_VERSIONS], n: 0 };
    let mut at = h.len;
    for _ in 0..h.arg {
        let s = head(b.get(at..)?)?;
        let end = at + item_len(b.get(at..)?, 2)?;
        if s.major != 3 {
            return None;
        }
        if out.n < MAX_VERSIONS {
            out.list[out.n] = b.get(at + s.len..end)?;
            out.n += 1;
        }
        at = end;
    }
    Some(out)
}
