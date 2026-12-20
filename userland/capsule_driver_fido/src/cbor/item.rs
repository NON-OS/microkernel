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

//! The length of one whole CBOR item at the front of the bytes, nested
//! items included. Every count a head gives is checked against the bytes
//! left before it is walked, since each item takes at least one, and the
//! nesting is held to DEPTH, so no answer from a key makes this loop long
//! or recurse deep.

use super::head::head;

/// How deep arrays, maps and tags may nest. A GetInfo answer nests three.
pub const DEPTH: u8 = 8;

/// The bytes of the item at the front of `b`, at nesting `depth`; None
/// when it runs past `b`, nests past DEPTH or holds a refused head.
pub fn item_len(b: &[u8], depth: u8) -> Option<usize> {
    if depth > DEPTH {
        return None;
    }
    let h = head(b)?;
    let mut at = h.len;
    match h.major {
        0 | 1 | 7 => Some(at),
        2 | 3 => {
            let end = at.checked_add(usize::try_from(h.arg).ok()?)?;
            (end <= b.len()).then_some(end)
        }
        4 | 5 => {
            let items = if h.major == 5 { h.arg.checked_mul(2)? } else { h.arg };
            if items > (b.len() - at) as u64 {
                return None;
            }
            for _ in 0..items {
                at += item_len(b.get(at..)?, depth + 1)?;
            }
            Some(at)
        }
        _ => Some(at + item_len(b.get(at..)?, depth + 1)?),
    }
}
