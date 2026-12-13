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

use crate::consts::{SIGN_DOMAIN, SIG_LEN};
use crate::frame::{field, frame};
use crate::record::Review;
use crate::refused::Refused;

/// The review `bytes` carry, or why they carry none.
pub fn read(bytes: &[u8]) -> Result<Review, Refused> {
    let f = frame(bytes)?;
    let review = Review {
        stars: f.head[5],
        release: field(f.head, 8)?,
        receipt: field(f.head, 40)?,
        written_at: u64::from_le_bytes(field(f.head, 72)?),
        key: field(f.head, 80)?,
        listing: Vec::from(f.listing),
        text: String::from(core::str::from_utf8(f.text).map_err(|_| Refused::Text)?),
    };
    review.check()?;
    let signed = bytes.get(..bytes.len().saturating_sub(SIG_LEN)).ok_or(Refused::Length)?;
    let sig = Signature::from_bytes(f.sig);
    let msg = [&SIGN_DOMAIN[..], signed].concat();
    if !verify(&review.key, &msg, &sig) {
        return Err(Refused::Signature);
    }
    Ok(review)
}
