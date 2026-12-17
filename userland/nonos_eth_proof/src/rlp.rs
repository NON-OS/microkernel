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

//! RLP read strictly: one encoding per value, so a node cannot send the
//! same item two ways. Short forms where they fit, no leading zero in a
//! length, a single byte below 0x80 never wrapped. Lengths are checked
//! against what is there before anything is sliced.

use crate::error::ProofError;

/// One item: its payload, and the whole encoding it came from.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Item<'a> {
    pub list: bool,
    pub body: &'a [u8],
    pub raw: &'a [u8],
}

impl Item<'_> {
    pub const EMPTY: Item<'static> = Item { list: false, body: &[], raw: &[] };
}

/// The item at the head of `b`, and what follows it.
pub fn next(b: &[u8]) -> Result<(Item<'_>, &[u8]), ProofError> {
    let (&lead, rest) = b.split_first().ok_or(ProofError::Rlp)?;
    let (list, long, short) = match lead {
        0x00..=0x7f => {
            let raw = b.get(..1).ok_or(ProofError::Rlp)?;
            return Ok((Item { list: false, body: raw, raw }, rest));
        }
        0x80..=0xb7 => (false, 0, lead.wrapping_sub(0x80)),
        0xb8..=0xbf => (false, lead.wrapping_sub(0xb7), 0),
        0xc0..=0xf7 => (true, 0, lead.wrapping_sub(0xc0)),
        0xf8..=0xff => (true, lead.wrapping_sub(0xf7), 0),
    };
    let (len, rest) = match long {
        0 => (usize::from(short), rest),
        n => long_len(rest, usize::from(n))?,
    };
    let body = rest.get(..len).ok_or(ProofError::Rlp)?;
    if !list && len == 1 && body.first().is_some_and(|&x| x < 0x80) {
        return Err(ProofError::Rlp);
    }
    let used = b.len().checked_sub(rest.len()).and_then(|h| h.checked_add(len));
    let raw = used.and_then(|u| b.get(..u)).ok_or(ProofError::Rlp)?;
    let after = rest.get(len..).ok_or(ProofError::Rlp)?;
    Ok((Item { list, body, raw }, after))
}

/// A length written in `n` big-endian bytes, which the short form could
/// not have held.
fn long_len(b: &[u8], n: usize) -> Result<(usize, &[u8]), ProofError> {
    let digits = b.get(..n).ok_or(ProofError::Rlp)?;
    if digits.first() == Some(&0) || n > core::mem::size_of::<usize>() {
        return Err(ProofError::Rlp);
    }
    let len =
        digits.iter().try_fold(0usize, |a, &d| a.checked_mul(256)?.checked_add(usize::from(d)));
    let len = len.ok_or(ProofError::Rlp)?;
    if len < 56 {
        return Err(ProofError::Rlp);
    }
    Ok((len, b.get(n..).ok_or(ProofError::Rlp)?))
}

/// `b` as exactly one item, with nothing after it.
pub fn single(b: &[u8]) -> Result<Item<'_>, ProofError> {
    match next(b)? {
        (item, []) => Ok(item),
        _ => Err(ProofError::Rlp),
    }
}

/// The items of a list body into `out`, in order; how many there were.
/// More items than `out` holds is refused, never cut short.
pub fn list_items<'a>(mut body: &'a [u8], out: &mut [Item<'a>]) -> Result<usize, ProofError> {
    let mut n = 0usize;
    while !body.is_empty() {
        let (item, rest) = next(body)?;
        *out.get_mut(n).ok_or(ProofError::Rlp)? = item;
        n = n.checked_add(1).ok_or(ProofError::Rlp)?;
        body = rest;
    }
    Ok(n)
}
