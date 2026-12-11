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

//! OP_WRITE_REVIEW: the review the person wrote on this machine, sent by
//! the desktop shell once they confirmed it: `u32 len | listing | u8 stars
//! | text`, the text to the end. The market signs it with its own key.

use alloc::vec::Vec;

use crate::body::listing_body;

/// The body, or None for a listing whose length does not fit its u32.
pub fn write_review_body(listing: &[u8], stars: u8, text: &[u8]) -> Option<Vec<u8>> {
    let mut body = listing_body(listing)?;
    body.push(stars);
    body.extend_from_slice(text);
    Some(body)
}

/// The listing, stars and text of a body, or None when it is cut.
pub fn parse_write_review(body: &[u8]) -> Option<(&[u8], u8, &[u8])> {
    let len = usize::try_from(u32::from_le_bytes(body.get(..4)?.try_into().ok()?)).ok()?;
    let end = len.checked_add(4)?;
    let listing = body.get(4..end)?;
    let (stars, text) = body.get(end..)?.split_first()?;
    Some((listing, *stars, text))
}
