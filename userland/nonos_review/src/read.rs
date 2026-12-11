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

//! The strict reader: a record of exactly the length its head names, every
//! field canonical, and the signature of its review key over the domain
//! and every byte before the signature. Anything else is refused.

use alloc::string::String;
use alloc::vec::Vec;

use nonos_ed25519::{verify, Signature};

use crate::consts::{HEAD_LEN, LISTING_MAX, MAGIC, SIGN_DOMAIN, SIG_LEN, TEXT_MAX, VERSION};
use crate::record::Review;
use crate::refused::Refused;

fn field<const N: usize>(b: &[u8], at: usize) -> Result<[u8; N], Refused> {
    let end = at.checked_add(N).ok_or(Refused::Length)?;
    b.get(at..end).and_then(|s| s.try_into().ok()).ok_or(Refused::Length)
}

fn len16(b: &[u8], at: usize) -> Result<usize, Refused> {
    Ok(usize::from(u16::from_le_bytes(field::<2>(b, at)?)))
}

/// The review `bytes` carry, or why they carry none.
pub fn read(bytes: &[u8]) -> Result<Review, Refused> {
    if bytes.len() < HEAD_LEN {
        return Err(Refused::Length);
    }
    if field::<4>(bytes, 0)? != MAGIC {
        return Err(Refused::Magic);
    }
    let [version, stars, r0, r1] = field::<4>(bytes, 4)?;
    if version != VERSION {
        return Err(Refused::Version);
    }
    if r0 != 0 || r1 != 0 {
        return Err(Refused::Reserved);
    }
    let (listing_len, text_len) = (len16(bytes, 112)?, len16(bytes, 114)?);
    if listing_len > LISTING_MAX {
        return Err(Refused::Listing);
    }
    if text_len > TEXT_MAX {
        return Err(Refused::Text);
    }
    let text_at = HEAD_LEN.checked_add(listing_len).ok_or(Refused::Length)?;
    let body_end = text_at.checked_add(text_len).ok_or(Refused::Length)?;
    if body_end.checked_add(SIG_LEN) != Some(bytes.len()) {
        return Err(Refused::Length);
    }
    let listing = bytes.get(HEAD_LEN..text_at).ok_or(Refused::Length)?;
    let text = bytes.get(text_at..body_end).ok_or(Refused::Length)?;
    let review = Review {
        stars,
        release: field(bytes, 8)?,
        receipt: field(bytes, 40)?,
        written_at: u64::from_le_bytes(field(bytes, 72)?),
        key: field(bytes, 80)?,
        listing: Vec::from(listing),
        text: String::from(core::str::from_utf8(text).map_err(|_| Refused::Text)?),
    };
    review.check()?;
    let signed = bytes.get(..body_end).ok_or(Refused::Length)?;
    let sig = Signature::from_bytes(&field::<SIG_LEN>(bytes, body_end)?);
    let msg = [&SIGN_DOMAIN[..], signed].concat();
    if !verify(&review.key, &msg, &sig) {
        return Err(Refused::Signature);
    }
    Ok(review)
}
