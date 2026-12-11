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

//! The records of reviews on the wire and on the disk: a count, then each
//! record with its length, `u16 count | (u16 len | record) * count`,
//! nothing after. The OP_GET_REVIEWS answer is `u16 mine` before that: the
//! first `mine` records were written on this machine, the rest came from
//! others, each part newest first. The records are NRV1 bytes, which the
//! window reads and checks again itself.

use alloc::vec::Vec;

/// The answer holding `records`, or None past what a count or length can say.
pub fn reviews_body(records: &[&[u8]]) -> Option<Vec<u8>> {
    let mut out = Vec::from(u16::try_from(records.len()).ok()?.to_le_bytes());
    for r in records {
        out.extend_from_slice(&u16::try_from(r.len()).ok()?.to_le_bytes());
        out.extend_from_slice(r);
    }
    Some(out)
}

/// The records of an answer, or None when it is cut, padded or miscounted.
pub fn parse_reviews(body: &[u8]) -> Option<Vec<&[u8]>> {
    let count = u16::from_le_bytes(body.get(..2)?.try_into().ok()?);
    let mut at = 2usize;
    let mut out = Vec::new();
    for _ in 0..count {
        let len =
            usize::from(u16::from_le_bytes(body.get(at..at.checked_add(2)?)?.try_into().ok()?));
        let start = at.checked_add(2)?;
        let end = start.checked_add(len)?;
        out.push(body.get(start..end)?);
        at = end;
    }
    (at == body.len()).then_some(out)
}

/// The OP_GET_REVIEWS answer: the reviews written here, then the others.
pub fn reviews_answer(mine: &[&[u8]], others: &[&[u8]]) -> Option<Vec<u8>> {
    let all: Vec<&[u8]> = mine.iter().chain(others).copied().collect();
    let body = reviews_body(&all)?;
    Some([&u16::try_from(mine.len()).ok()?.to_le_bytes()[..], &body].concat())
}

/// How many of the records of an answer were written on the machine that
/// answered, and the records; None when cut, padded or miscounted.
pub fn parse_reviews_answer(body: &[u8]) -> Option<(usize, Vec<&[u8]>)> {
    let mine = usize::from(u16::from_le_bytes(body.get(..2)?.try_into().ok()?));
    let records = parse_reviews(body.get(2..)?)?;
    (mine <= records.len()).then_some((mine, records))
}
