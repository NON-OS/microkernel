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
//! A publish: the proposal checked strictly, the person asked first, and
//! the sealed index the market reads verified under the developer key.

use devkey_proofs::derive::{key_id, keypair, CONTEXT};
use devkey_proofs::publish::{publish, Why};
use nonos_dev_listing::{proposal, Built, Refusal, PROPOSAL_MAX};
use nonos_ed25519::{verify, Signature};
use nonos_marketplace_abi::{decode_index, release_signing_bytes};

const MANIFEST: &[u8] = include_bytes!("../../nonos_dev/templates/rust/app.manifest");

fn doc(key: [u8; 32]) -> Vec<u8> {
    let m = nonos_dev::parse(MANIFEST).unwrap();
    let b = Built {
        manifest: &m,
        manifest_bytes: MANIFEST,
        program: b"\x7fELF built here",
        recipe: [7; 32],
        tag: b"the start tag of this machine",
        package_path: "/home/app-name/out/app-name",
        publisher_name: "this machine",
        description: "a first app",
    };
    proposal(&b, key)
}

fn sig(b: &[u8]) -> Signature {
    Signature::from_bytes(&b.try_into().unwrap())
}

#[test]
fn a_granted_publish_is_an_index_that_verifies_under_the_developer_key() {
    let key = keypair(&[3; 32]);
    let (asked, sealed) = publish(&doc(key.public), &key, 41, 1_700_000_000_000, |_| true);
    let asked = asked.unwrap();
    assert_eq!(asked.app, "app-name");
    assert_eq!(asked.digest, *blake3::hash(&doc(key.public)).as_bytes());
    let blob = sealed.unwrap();
    let d = decode_index(&blob).unwrap();
    assert_eq!((d.index.operator_pubkey, d.index.serial), (key.public, 41));
    assert!(verify(&key.public, d.signed_bytes, &sig(&d.index.index_signature)));
    let r = &d.index.entries[0].releases[0];
    assert!(verify(&key.public, &release_signing_bytes(r), &sig(&r.publisher_signature)));
    assert_eq!(asked.release, r.release_id);
}

#[test]
fn a_refused_question_signs_nothing() {
    let key = keypair(&[3; 32]);
    let (asked, sealed) = publish(&doc(key.public), &key, 1, 1, |_| false);
    assert!(asked.is_some(), "the person was asked");
    assert_eq!(sealed.unwrap_err(), Why::Consent);
}

#[test]
fn a_proposal_that_is_not_one_whole_listing_of_this_key_is_refused_before_asking() {
    let key = keypair(&[3; 32]);
    let good = doc(key.public);
    let mut trailing = good.clone();
    trailing.push(0);
    let cases: [(Vec<u8>, Refusal); 5] = [
        (good[..good.len() - 9].to_vec(), Refusal::Unreadable),
        (trailing, Refusal::Unreadable),
        (vec![0; PROPOSAL_MAX + 1], Refusal::TooLong),
        (Vec::new(), Refusal::Unreadable),
        (doc(keypair(&[4; 32]).public), Refusal::NotThisKey),
    ];
    for (bad, why) in cases {
        let mut asked = false;
        let (summary, sealed) = publish(&bad, &key, 1, 1, |_| {
            asked = true;
            true
        });
        assert!(!asked && summary.is_none(), "{why:?} asked the person");
        assert_eq!(sealed.unwrap_err(), Why::Listing(why));
    }
}

#[test]
fn the_key_is_this_machine_alone_and_the_same_every_boot() {
    assert_eq!(keypair(&[3; 32]).public, keypair(&[3; 32]).public);
    assert_ne!(keypair(&[3; 32]).public, keypair(&[4; 32]).public);
    let other = nonos_ed25519::KeyPair::from_seed(blake3::derive_key("another use", &[3; 32]));
    assert_ne!(other.public, keypair(&[3; 32]).public, "{CONTEXT} names this key alone");
    let k = keypair(&[3; 32]);
    assert_eq!(key_id(&k.public), *blake3::hash(&k.public).as_bytes());
}
