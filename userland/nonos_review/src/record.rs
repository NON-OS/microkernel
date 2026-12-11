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

//! A review as its writer means it, and its bytes before the signature.

use alloc::string::String;
use alloc::vec::Vec;

use crate::consts::{MAGIC, VERSION, WRITTEN_BEFORE};
use crate::refused::Refused;
use crate::words::{listing_ok, text_ok};

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Review {
    /// One to five.
    pub stars: u8,
    /// BLAKE3 of the package of the release reviewed; never zero, which a
    /// release pinned by its chunk root alone carries.
    pub release: [u8; 32],
    /// BLAKE3 of the install receipt the writing machine holds for it.
    pub receipt: [u8; 32],
    /// Unix seconds, as the writing machine read its clock: above zero and
    /// before the year 2100.
    pub written_at: u64,
    /// The Ed25519 review key of the writing machine.
    pub key: [u8; 32],
    pub listing: Vec<u8>,
    pub text: String,
}

impl Review {
    /// Every field the reader would refuse is refused here first, so no
    /// machine signs a record another would not read.
    pub fn check(&self) -> Result<(), Refused> {
        if !(1..=5).contains(&self.stars) {
            return Err(Refused::Stars);
        }
        if self.release == [0; 32] {
            return Err(Refused::Release);
        }
        if !(1..WRITTEN_BEFORE).contains(&self.written_at) {
            return Err(Refused::Time);
        }
        if !listing_ok(&self.listing) {
            return Err(Refused::Listing);
        }
        if !text_ok(self.text.as_bytes()) {
            return Err(Refused::Text);
        }
        Ok(())
    }

    /// The record before its signature: the bytes the signature covers.
    pub fn unsigned(&self) -> Result<Vec<u8>, Refused> {
        self.check()?;
        let listing_len = u16::try_from(self.listing.len()).map_err(|_| Refused::Listing)?;
        let text_len = u16::try_from(self.text.len()).map_err(|_| Refused::Text)?;
        let mut out = Vec::new();
        out.extend_from_slice(&MAGIC);
        out.extend_from_slice(&[VERSION, self.stars, 0, 0]);
        out.extend_from_slice(&self.release);
        out.extend_from_slice(&self.receipt);
        out.extend_from_slice(&self.written_at.to_le_bytes());
        out.extend_from_slice(&self.key);
        out.extend_from_slice(&listing_len.to_le_bytes());
        out.extend_from_slice(&text_len.to_le_bytes());
        out.extend_from_slice(&self.listing);
        out.extend_from_slice(self.text.as_bytes());
        Ok(out)
    }
}
