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
//! A seal once the person approved: the kept proposal checked strictly, and
//! the sealed index the market reads verified under the developer key.

use devkey_proofs::derive::{key_id, keypair, CONTEXT};
use devkey_proofs::publish::publish;
use nonos_dev_listing::{proposal, Built, Refusal, PROPOSAL_MAX};
use nonos_ed25519::{verify, Signature};
use nonos_marketplace_abi::{decode_index, release_signing_bytes};

const MANIFEST: &[u8] = include_bytes!("../../nonos_dev/templates/rust/app.manifest");
const APP: &[u8] = b"app-name";

fn doc(key: [u8; 32]) -> Vec<u8> {
    let m = nonos_dev::parse(MANIFEST).unwrap();
    let b = Built {
        manifest: &m,
        manifest_bytes: MANIFEST,
        program: b"\x7fELF built here",
        recipe: [7; 32],
        tag: b"the start tag of this machine",
        trailer: b"the v5 trailer of the program",
        root: [5; 32],
        receipt: b"the receipt of the build",
        publisher_name: "this machine",
        description: "a first app",
    };
    proposal(&b, key)
}

fn sig(b: &[u8]) -> Signature {
    Signature::from_bytes(&b.try_into().unwrap())
}

#[test]
fn an_approved_publish_is_an_index_that_verifies_under_the_developer_key() {
    let key = keypair(&[3; 32], APP);
    let blob = publish(&doc(key.public), &key, 41, 1_700_000_000_000).unwrap();
    let d = decode_index(&blob).unwrap();
    assert_eq!((d.index.operator_pubkey, d.index.serial), (key.public, 41));
    assert!(verify(&key.public, d.signed_bytes, &sig(&d.index.index_signature)));
    let r = &d.index.entries[0].releases[0];
    assert!(verify(&key.public, &release_signing_bytes(r), &sig(&r.publisher_signature)));
}

#[test]
fn a_proposal_that_is_not_one_whole_listing_of_this_key_seals_nothing() {
    let key = keypair(&[3; 32], APP);
    let good = doc(key.public);
    let mut trailing = good.clone();
    trailing.push(0);
    let cases: [(Vec<u8>, Refusal); 5] = [
        (good[..good.len() - 9].to_vec(), Refusal::Unreadable),
        (trailing, Refusal::Unreadable),
        (vec![0; PROPOSAL_MAX + 1], Refusal::TooLong),
        (Vec::new(), Refusal::Unreadable),
        (doc(keypair(&[4; 32], APP).public), Refusal::NotThisKey),
    ];
    for (bad, why) in cases {
        assert_eq!(publish(&bad, &key, 1, 1).unwrap_err(), why);
    }
}

#[test]
fn the_key_is_this_machine_and_app_alone_and_the_same_every_boot() {
    assert_eq!(keypair(&[3; 32], APP).public, keypair(&[3; 32], APP).public);
    assert_ne!(keypair(&[3; 32], APP).public, keypair(&[4; 32], APP).public);
    let other = nonos_ed25519::KeyPair::from_seed(blake3::derive_key("another use", &[3; 32]));
    assert_ne!(other.public, keypair(&[3; 32], APP).public, "{CONTEXT} names this key alone");
    let v1 = nonos_ed25519::KeyPair::from_seed(blake3::derive_key(
        "NONOS keyring developer key v1",
        &[3; 32],
    ));
    assert_ne!(v1.public, keypair(&[3; 32], APP).public, "not the one machine key of v1");
    let k = keypair(&[3; 32], APP);
    assert_eq!(key_id(&k.public), *blake3::hash(&k.public).as_bytes());
}

#[test]
fn two_apps_of_one_machine_have_keys_no_listing_links() {
    let a = keypair(&[3; 32], b"notes").public;
    assert_eq!(a, keypair(&[3; 32], b"notes").public, "the same app, the same key");
    assert_ne!(a, keypair(&[3; 32], b"notez").public);
    assert_ne!(a, keypair(&[3; 32], b"note").public, "a name and its prefix differ");
    assert_ne!(keypair(&[3; 32], b"").public, keypair(&[3; 32], b"\0").public, "the length counts");
}
