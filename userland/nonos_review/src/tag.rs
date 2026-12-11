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

//! The id of a record, and the tag the writing machine keys one review per
//! install receipt of a listing by.

use crate::consts::TAG_CONTEXT;

/// BLAKE3 of the whole record: the name of one record.
pub fn id(record: &[u8]) -> [u8; 32] {
    *blake3::hash(record).as_bytes()
}

/// One review per receipt per listing, kept by the writing machine, which
/// alone holds the receipt; a reader cannot check a receipt and keys by
/// listing and key instead (abi/review.md section 5). The listing is length
/// prefixed, so no two pairs of listing and receipt share their input.
pub fn tag(listing: &[u8], receipt: &[u8; 32]) -> [u8; 32] {
    let mut h = blake3::Hasher::new_derive_key(TAG_CONTEXT);
    h.update(&(listing.len() as u64).to_le_bytes());
    h.update(listing);
    h.update(receipt);
    *h.finalize().as_bytes()
}
