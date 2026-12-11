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
//! The Agora listing of an app built with `nonos dev`: what the market is
//! What the Terminal hands the key holder and what comes back. The
//! proposal is the entry document with its one release unsigned; the key
//! holder checks it strictly (checked), shows the person what it would sign
//! (summary), then seals it: the release signed over release_signing_bytes
//! and a one-entry index signed over its canonical bytes, both by the
//! developer key, the form the market reads for a local listing.

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use nonos_marketplace_abi::{
    decode_entry_document, encode_and_sign, encode_entry_document, release_signing_bytes,
    MarketplaceEntry, MarketplaceIndex, CURRENT_SCHEMA,
};

use super::fields::{entry, release, Built, APP_PREFIX};

/// The largest proposal a key holder reads.
pub const PROPOSAL_MAX: usize = 64 * 1024;
/// The operator a local index names: this machine, not a market operator.
pub const OPERATOR_ID: &str = "local";

#[derive(Debug, PartialEq, Eq)]
pub enum Refusal {
    TooLong,
    /// Not one whole entry document of the current schema.
    Unreadable,
    /// Not exactly one release with its schema 3 fields.
    Shape,
    /// The entry names another publisher key.
    NotThisKey,
    /// The id is not `community.` and a name.
    NotCommunity,
    /// The release already carries a signature.
    AlreadySigned,
}

/// The id a person reads for a developer key: BLAKE3-256 of the public key,
/// as the keyring and the Marketplace window show it.
pub fn key_id(public: &[u8; 32]) -> [u8; 32] {
    *blake3::hash(public).as_bytes()
}

/// The unsigned proposal for what `nonos dev build` left.
pub fn proposal(b: &Built<'_>, publisher: [u8; 32]) -> Vec<u8> {
    encode_entry_document(&entry(b, publisher, release(b)))
}

fn checked(doc: &[u8], key: [u8; 32]) -> Result<MarketplaceEntry, Refusal> {
    if doc.len() > PROPOSAL_MAX {
        return Err(Refusal::TooLong);
    }
    let e = decode_entry_document(doc).map_err(|_| Refusal::Unreadable)?;
    if e.releases.len() != 1 || e.releases[0].ext.is_none() {
        return Err(Refusal::Shape);
    }
    if e.publisher_pubkey != key {
        return Err(Refusal::NotThisKey);
    }
    if !e.listing_id.strip_prefix(APP_PREFIX).is_some_and(|n| !n.is_empty()) {
        return Err(Refusal::NotCommunity);
    }
    if !e.releases[0].publisher_signature.is_empty() {
        return Err(Refusal::AlreadySigned);
    }
    Ok(e)
}

/// The app name, release id and BLAKE3-256 of the proposal, for the
/// question put to the person before anything is signed.
pub fn summary(doc: &[u8], key: [u8; 32]) -> Result<(String, String, [u8; 32]), Refusal> {
    let e = checked(doc, key)?;
    let release = e.releases[0].release_id.clone();
    Ok((e.name, release, *blake3::hash(doc).as_bytes()))
}

/// The sealed one-entry index. `sign` is handed each message to sign, the
/// release first and the index after; the key stays with it.
pub fn seal(
    doc: &[u8],
    key: [u8; 32],
    serial: u64,
    at_ms: u64,
    mut sign: impl FnMut(&[u8]) -> [u8; 64],
) -> Result<Vec<u8>, Refusal> {
    let mut e = checked(doc, key)?;
    let r = &mut e.releases[0];
    r.publisher_signature = sign(&release_signing_bytes(r)).to_vec();
    let index = MarketplaceIndex {
        schema_version: CURRENT_SCHEMA,
        operator_id: String::from(OPERATOR_ID),
        operator_pubkey: key,
        published_at_ms: at_ms,
        serial,
        entries: vec![e],
        index_signature: Vec::new(),
    };
    encode_and_sign(index, &mut sign).map(|(blob, _)| blob).map_err(|_| Refusal::Shape)
}
