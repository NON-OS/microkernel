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

//! A host signer the tests sign with and the market verifies with: the
//! signature is BLAKE3 of the key and the bytes, twice. Only the market rule
//! is under test here, not Ed25519, which capsule_market/src/verify checks.

use nonos_marketplace_abi::{
    encode_and_sign, release_signing_bytes, MarketplaceIndex, ValidationStatus,
};

use crate::release_tests::index;
use crate::verify::{Verdict, Verifier};

pub const DEV: [u8; 32] = [0x44; 32];

pub fn sign(key: &[u8; 32], bytes: &[u8]) -> [u8; 64] {
    let h = blake3::Hasher::new().update(key).update(bytes).finalize();
    let mut out = [0u8; 64];
    out[..32].copy_from_slice(h.as_bytes());
    out[32..].copy_from_slice(h.as_bytes());
    out
}

pub struct Signer;

impl Verifier for Signer {
    fn verify(&self, signed_bytes: &[u8], signature: &[u8], pubkey: &[u8; 32]) -> Verdict {
        if signature == sign(pubkey, signed_bytes) {
            Verdict::Accepted
        } else {
            Verdict::Refused
        }
    }
}

/// A one-entry index of `listing_id` as `nonos dev publish` writes it: the
/// key as operator and publisher, the release signed by it, not validated.
pub fn local_index(listing_id: &str, key: [u8; 32]) -> MarketplaceIndex {
    let mut index = index();
    index.entries.truncate(1);
    index.operator_pubkey = key;
    let entry = &mut index.entries[0];
    entry.listing_id = String::from(listing_id);
    entry.publisher_pubkey = key;
    for release in &mut entry.releases {
        release.validation.status = ValidationStatus::Pending;
        release.publisher_signature = sign(&key, &release_signing_bytes(release)).to_vec();
    }
    index
}

pub fn local_blob(index: MarketplaceIndex) -> Vec<u8> {
    let key = index.operator_pubkey;
    encode_and_sign(index, |b| sign(&key, b)).expect("a well formed index encodes").0
}
