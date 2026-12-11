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
//! The release signed by the developer key, over the bytes the market
//! checks (release_signing_bytes, the v3 domain), and the two documents.

use alloc::vec::Vec;

use nonos_marketplace_abi::{
    encode_entry_document, encode_release_document, release_signing_bytes,
};

use super::fields::{entry, release, Built};

pub struct Documents {
    pub entry: Vec<u8>,
    pub release: Vec<u8>,
}

/// The release with its signature, or None when the signer gives none.
/// `sign` is handed exactly the bytes to sign; the key stays with it.
pub fn signed(
    b: &Built<'_>,
    sign: impl FnOnce(&[u8]) -> Option<[u8; 64]>,
) -> Option<nonos_marketplace_abi::CapsuleRelease> {
    let mut r = release(b);
    r.publisher_signature = sign(&release_signing_bytes(&r))?.to_vec();
    Some(r)
}

/// Both documents for the market, signed by the key `publisher` names.
pub fn documents(
    b: &Built<'_>,
    publisher: [u8; 32],
    sign: impl FnOnce(&[u8]) -> Option<[u8; 64]>,
) -> Option<Documents> {
    let r = signed(b, sign)?;
    let release = encode_release_document(&r)?;
    Some(Documents { entry: encode_entry_document(&entry(b, publisher, r)), release })
}
