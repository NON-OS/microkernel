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
//! The Agora listing of an app built with `nonos dev`: its entry and
//! The proposal sealed by the developer key into a one-entry index, read
//! back and verified as the market verifies an index, and every proposal a
//! key holder must refuse.

#[path = "support/app.rs"]
mod common;

use common::{built, MANIFEST};
use nonos_dev_listing::{proposal, seal, summary, Refusal, OPERATOR_ID, PROPOSAL_MAX};
use nonos_ed25519::{sign, verify, KeyPair, Signature};
use nonos_marketplace_abi::{decode_index, encode_entry_document, release_signing_bytes};

fn key() -> KeyPair {
    KeyPair::from_seed([9; 32])
}

fn doc(publisher: [u8; 32]) -> Vec<u8> {
    proposal(&built(&nonos_dev::parse(MANIFEST).unwrap()), publisher)
}

fn sealed(k: &KeyPair, d: &[u8]) -> Result<Vec<u8>, Refusal> {
    seal(d, k.public, 3, 1_700_000_000_000, |m| sign(k, m).to_bytes())
}

fn sig(b: &[u8]) -> Signature {
    Signature::from_bytes(&b.try_into().unwrap())
}

#[test]
fn a_sealed_index_verifies_under_the_developer_key_twice() {
    let k = key();
    let blob = sealed(&k, &doc(k.public)).unwrap();
    let d = decode_index(&blob).unwrap();
    assert_eq!((d.index.operator_pubkey, d.index.serial), (k.public, 3));
    assert_eq!(d.index.operator_id, OPERATOR_ID);
    assert!(verify(&k.public, d.signed_bytes, &sig(&d.index.index_signature)));
    let r = &d.index.entries[0].releases[0];
    assert!(verify(&k.public, &release_signing_bytes(r), &sig(&r.publisher_signature)));
    let other = KeyPair::from_seed([8; 32]);
    assert!(!verify(&other.public, d.signed_bytes, &sig(&d.index.index_signature)));
}

#[test]
fn the_summary_names_what_would_be_signed() {
    let k = key();
    let d = doc(k.public);
    let (name, release, digest) = summary(&d, k.public).unwrap();
    assert_eq!(name, "app-name");
    assert!(release.starts_with("app-name-") && release.len() == "app-name-".len() + 16);
    assert_eq!(digest, *blake3::hash(&d).as_bytes());
}

#[test]
fn a_proposal_for_another_key_or_id_is_refused() {
    let k = key();
    assert_eq!(sealed(&k, &doc([1; 32])), Err(Refusal::NotThisKey));
    let mut e = nonos_marketplace_abi::decode_entry_document(&doc(k.public)).unwrap();
    e.listing_id = String::from("linux.app-name");
    assert_eq!(sealed(&k, &encode_entry_document(&e)), Err(Refusal::NotCommunity));
    e.listing_id = String::from("community.");
    assert_eq!(sealed(&k, &encode_entry_document(&e)), Err(Refusal::NotCommunity));
}

#[test]
fn a_signed_or_misshapen_proposal_is_refused() {
    let k = key();
    let mut e = nonos_marketplace_abi::decode_entry_document(&doc(k.public)).unwrap();
    e.releases[0].publisher_signature = vec![0; 64];
    assert_eq!(sealed(&k, &encode_entry_document(&e)), Err(Refusal::AlreadySigned));
    e.releases[0].publisher_signature.clear();
    let one = e.releases[0].clone();
    e.releases.push(one);
    assert_eq!(sealed(&k, &encode_entry_document(&e)), Err(Refusal::Shape));
    e.releases.clear();
    assert_eq!(sealed(&k, &encode_entry_document(&e)), Err(Refusal::Shape));
}

#[test]
fn truncated_trailing_or_oversize_bytes_are_refused() {
    let k = key();
    let d = doc(k.public);
    assert_eq!(sealed(&k, &d[..d.len() - 1]), Err(Refusal::Unreadable));
    let mut more = d.clone();
    more.push(0);
    assert_eq!(sealed(&k, &more), Err(Refusal::Unreadable));
    assert_eq!(sealed(&k, &vec![0; PROPOSAL_MAX + 1]), Err(Refusal::TooLong));
    assert_eq!(sealed(&k, &[]), Err(Refusal::Unreadable));
}

#[test]
fn nothing_is_signed_for_a_refused_proposal() {
    let k = key();
    let mut asked = 0;
    let got = seal(&doc([1; 32]), k.public, 1, 0, |m| {
        asked += 1;
        sign(&k, m).to_bytes()
    });
    assert_eq!((got, asked), (Err(Refusal::NotThisKey), 0));
}
