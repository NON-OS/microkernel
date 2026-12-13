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
//! The framing of a record, before any field is read: a head of HEAD_LEN
//! bytes with the magic, the version and zero reserved bytes, a listing and
//! a text no longer than their limits, the signature, and not a byte more.
//! formal/Formal/Review/Frame.lean models these checks in this order and
//! proves what they accept; formal/scripts/review_diff.sh runs this file.

use crate::consts::{HEAD_LEN, LISTING_MAX, MAGIC, SIG_LEN, TEXT_MAX, VERSION};
use crate::refused::Refused;

/// One record, cut where its head says: every byte of it is in one part.
pub struct Frame<'a> {
    pub head: &'a [u8; HEAD_LEN],
    pub listing: &'a [u8],
    pub text: &'a [u8],
    pub sig: &'a [u8; SIG_LEN],
}

pub(crate) fn field<const N: usize>(b: &[u8], at: usize) -> Result<[u8; N], Refused> {
    let end = at.checked_add(N).ok_or(Refused::Length)?;
    b.get(at..end).and_then(|s| s.try_into().ok()).ok_or(Refused::Length)
}

fn len16(b: &[u8], at: usize) -> Result<usize, Refused> {
    Ok(usize::from(u16::from_le_bytes(field::<2>(b, at)?)))
}

/// The parts of `bytes`, or the first check they fail.
pub fn frame(bytes: &[u8]) -> Result<Frame<'_>, Refused> {
    let (head, rest) = bytes.split_first_chunk::<HEAD_LEN>().ok_or(Refused::Length)?;
    if field::<4>(head, 0)? != MAGIC {
        return Err(Refused::Magic);
    }
    let [version, _stars, r0, r1] = field::<4>(head, 4)?;
    if version != VERSION {
        return Err(Refused::Version);
    }
    if r0 != 0 || r1 != 0 {
        return Err(Refused::Reserved);
    }
    let (listing_len, text_len) = (len16(head, 112)?, len16(head, 114)?);
    if listing_len > LISTING_MAX {
        return Err(Refused::Listing);
    }
    if text_len > TEXT_MAX {
        return Err(Refused::Text);
    }
    let body = listing_len.checked_add(text_len).ok_or(Refused::Length)?;
    if body.checked_add(SIG_LEN) != Some(rest.len()) {
        return Err(Refused::Length);
    }
    let (listing, rest) = rest.split_at_checked(listing_len).ok_or(Refused::Length)?;
    let (text, sig) = rest.split_at_checked(text_len).ok_or(Refused::Length)?;
    let sig = sig.try_into().map_err(|_| Refused::Length)?;
    Ok(Frame { head, listing, text, sig })
}
