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
//! What another machine checks of a release of an app built with
//! The release of a listing published on another machine is read from the
//! sealed index of `nonos dev publish` only when the index and its release
//! verify under the key the entry names, for the app asked about; and what
//! it reads is what the check passes.

pub mod support;

use nonos_dev_listing::{proposal_quoted, seal, Built};
use nonos_dev_release_check::{check, listed, Refused};
use nonos_ed25519::{sign, KeyPair};
use nonos_hash::sha256;
use support::{
    app, app_with, fields, hash, quoted::quoted_build, MANIFEST, OTHER, PROGRAM, RECIPE,
};

const NAME: &str = "app-name";

/// The index `seed` seals for the app built from PROGRAM, with its receipt
/// quoted for the key of the listing, and that receipt.
fn sealed(seed: u8) -> (Vec<u8>, support::App) {
    let kp = KeyPair::from_seed([seed; 32]);
    let a = app_with(PROGRAM, |t| quoted_build(PROGRAM, RECIPE, sha256(t), kp.public));
    let m = nonos_dev::parse(MANIFEST).unwrap();
    let built = Built {
        manifest: &m,
        manifest_bytes: MANIFEST,
        program: PROGRAM,
        recipe: RECIPE,
        tag: b"the start tag of the building machine",
        trailer: &a.trailer,
        root: a.root,
        publisher_name: "this machine",
        description: "a first app",
        receipt: &a.receipt,
    };
    let doc = proposal_quoted(&built, kp.public, hash(&a.receipt));
    (seal(&doc, kp.public, 1, 2, |b| sign(&kp, b).to_bytes()).unwrap(), a)
}

#[test]
fn a_sealed_listing_reads_as_the_release_it_seals_and_its_files_pass() {
    let (blob, a) = sealed(3);
    let l = listed(&blob, NAME).expect("the listing reads");
    assert_eq!(l.publisher, KeyPair::from_seed([3; 32]).public);
    let shown = fields(&a.release);
    assert_eq!(l.package_hash, shown.package_hash);
    assert_eq!(l.zk_trailer_hash, shown.zk_trailer_hash);
    assert_eq!(l.capabilities, a.release.required_capabilities);
    let ok = check(&l.release(), PROGRAM, &a.trailer, &a.receipt).expect("the files pass");
    assert_eq!((ok.measurement, ok.caps, ok.root), (hash(PROGRAM), a.required, a.root));
}

#[test]
fn files_not_of_the_listing_fail_the_check_under_it() {
    let (blob, a) = sealed(3);
    let l = listed(&blob, NAME).unwrap();
    let other_key = app(PROGRAM);
    let r = check(&l.release(), PROGRAM, &other_key.trailer, &other_key.receipt);
    assert_eq!(r, Err(Refused::ReceiptHash), "a receipt the listing does not name");
    assert_eq!(check(&l.release(), OTHER, &a.trailer, &a.receipt), Err(Refused::Package));
    let (blob4, _) = sealed(4);
    let under4 = listed(&blob4, NAME).unwrap();
    assert!(check(&under4.release(), PROGRAM, &a.trailer, &a.receipt).is_err());
}

#[test]
fn a_listing_of_another_app_is_no_listing() {
    let (blob, _) = sealed(3);
    assert_eq!(listed(&blob, "other"), None);
    assert_eq!(listed(&blob, "community.app-name"), None);
}

#[test]
fn any_changed_byte_of_the_index_is_no_listing_or_the_same_listing() {
    let (blob, _) = sealed(3);
    let honest = listed(&blob, NAME).unwrap();
    for at in 0..blob.len() {
        let mut b = blob.clone();
        b[at] ^= 0x01;
        if let Some(l) = listed(&b, NAME) {
            assert_eq!(l, honest, "byte {at} changed what the listing says");
        }
    }
    assert_eq!(listed(&blob[..blob.len() - 1], NAME), None);
    assert_eq!(listed(&[], NAME), None);
}
