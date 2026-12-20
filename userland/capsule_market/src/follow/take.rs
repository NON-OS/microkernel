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
//! A release fetched whole, taken only when its own bytes give the release
//! hash and release id the proven row holds. Settle checks the hash too;
//! the market does not take its word for it. Pure.

use nonos_marketplace_abi::{decode_release_document, release_hash, release_id};
use nonos_marketplace_abi::{CapsuleRelease, Keccak};

use super::rows::Row;

/// The release `bytes` hold, when it is the one `row` proves.
pub fn checked(k: &impl Keccak, row: &Row, bytes: &[u8]) -> Option<CapsuleRelease> {
    let release = decode_release_document(bytes).ok()?;
    let listed = &row.listed;
    let id = release_id(k, &listed.listing_id, &release.release_id);
    (release_hash(k, &release) == Some(listed.release_hash) && id == listed.release_id)
        .then_some(release)
}
