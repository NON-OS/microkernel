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
    encode_and_sign, encode_entry_document, release_signing_bytes, MarketplaceIndex, CURRENT_SCHEMA,
};

use super::check::{checked, Refusal};
use super::fields::{entry, Built};
use super::parts::parts;

/// The operator a local index names: this machine, not a market operator.
pub const OPERATOR_ID: &str = "local";

/// The id a person reads for a developer key: BLAKE3-256 of the public key,
/// as the keyring and the Marketplace window show it.
pub fn key_id(public: &[u8; 32]) -> [u8; 32] {
    *blake3::hash(public).as_bytes()
}

/// The unsigned proposal for what `nonos dev build` left.
pub fn proposal(b: &Built<'_>, publisher: [u8; 32]) -> Vec<u8> {
    encode_entry_document(&entry(&parts(b), publisher))
}

/// The proposal whose anchor 3 is `receipt_hash`, the hash of the receipt
/// quoted at publish that the keyring keeps until the person answers
/// (ADR 0003), in place of the receipt of the build.
pub fn proposal_quoted(b: &Built<'_>, publisher: [u8; 32], receipt_hash: [u8; 32]) -> Vec<u8> {
    let mut p = parts(b);
    p.receipt_hash = receipt_hash;
    encode_entry_document(&entry(&p, publisher))
}

/// The app name, release id and BLAKE3-256 of the proposal, for the
/// question put to the person before anything is signed.
pub fn summary(doc: &[u8], key: [u8; 32]) -> Result<(String, String, [u8; 32]), Refusal> {
    let e = checked(doc, key)?;
    let release = e.releases[0].release_id.clone();
    Ok((e.name, release, *blake3::hash(doc).as_bytes()))
}

/// Anchor 3 of the proposal: BLAKE3 of the receipt it names (ADR 0003).
pub fn receipt_anchor(doc: &[u8], key: [u8; 32]) -> Result<[u8; 32], Refusal> {
    let e = checked(doc, key)?;
    let anchors = e.releases[0].ext.as_ref().map(|x| x.proof_anchors.as_slice());
    anchors.and_then(|a| a.get(3).copied()).ok_or(Refusal::Shape)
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
