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
//! The documents nonos dev publish hands the market, read back with the
//! market decoder, and the release signature checked as the market checks
//! it: Ed25519 by the entry key over release_signing_bytes.

use nonos_dev_listing::{capabilities, documents, Built, APP_PREFIX, ARCH};
use nonos_ed25519::{sign, verify, KeyPair, Signature};
use nonos_marketplace_abi::{
    commerce_hash_input, decode_entry_document, decode_release_document, release_signing_bytes,
    PriceKind, SettleMode,
};

const MANIFEST: &[u8] = include_bytes!("../../nonos_dev/templates/rust/app.manifest");
const PROGRAM: &[u8] = b"\x7fELF a program nonos dev build wrote";

fn built<'a>(m: &'a nonos_dev::Manifest) -> Built<'a> {
    Built {
        manifest: m,
        manifest_bytes: MANIFEST,
        program: PROGRAM,
        recipe: [7; 32],
        package_path: "/home/app-name/out/app-name",
        publisher_name: "this machine",
        description: "a first app",
    }
}

fn key() -> KeyPair {
    KeyPair::from_seed([9; 32])
}

#[test]
fn the_documents_read_back_as_the_market_reads_them() {
    let m = nonos_dev::parse(MANIFEST).unwrap();
    let k = key();
    let docs = documents(&built(&m), k.public, |b| Some(sign(&k, b).to_bytes())).unwrap();
    let e = decode_entry_document(&docs.entry).unwrap();
    let r = decode_release_document(&docs.release).unwrap();
    assert_eq!(e.listing_id, format!("{APP_PREFIX}app-name"));
    assert_eq!((e.name.as_str(), e.publisher_pubkey), ("app-name", k.public));
    assert!(matches!(e.price.kind, PriceKind::Free));
    let c = e.commerce.as_ref().unwrap();
    assert!(c.settle_mode == SettleMode::Free && c.payee == [0; 20] && c.unit_price == 0);
    let hash = *blake3::hash(&commerce_hash_input(c)).as_bytes();
    assert_eq!(r.ext.as_ref().unwrap().commerce_hash, hash, "the release binds the free block");
    assert_eq!(r.package_hash, *blake3::hash(PROGRAM).as_bytes());
    assert_eq!(r.manifest_hash, *blake3::hash(MANIFEST).as_bytes());
    assert_eq!(e.capsule_id, r.package_hash);
    assert_eq!(r.package_url, "local:/home/app-name/out/app-name");
    assert_eq!(r.supported_arches, [ARCH]);
    assert_eq!(r.required_capabilities, ["run", "keep its own files"]);
    assert_eq!(r.zk_trailer_hash, [0; 32], "no prover has measured it");
    assert_eq!(r.ext.as_ref().unwrap().proof_anchors, [[7; 32]], "the recipe digest");
    assert_eq!(e.releases.len(), 1);
}

#[test]
fn the_release_is_signed_by_the_entry_key_over_the_market_bytes() {
    let m = nonos_dev::parse(MANIFEST).unwrap();
    let k = key();
    let docs = documents(&built(&m), k.public, |b| Some(sign(&k, b).to_bytes())).unwrap();
    let r = decode_release_document(&docs.release).unwrap();
    let sig: [u8; 64] = r.publisher_signature.as_slice().try_into().unwrap();
    let msg = release_signing_bytes(&r);
    assert!(msg.windows(28).any(|w| w == b"NONOS.marketplace.release.v3"), "the v3 domain");
    assert!(verify(&k.public, &msg, &Signature::from_bytes(&sig)));
    let other = KeyPair::from_seed([8; 32]);
    assert!(!verify(&other.public, &msg, &Signature::from_bytes(&sig)));
}

#[test]
fn no_signature_means_no_documents() {
    let m = nonos_dev::parse(MANIFEST).unwrap();
    assert!(documents(&built(&m), key().public, |_| None).is_none());
}

#[test]
fn capabilities_are_the_manifest_words_in_table_order() {
    let all: u64 = nonos_dev::WORDS.iter().map(|(_, b)| *b).fold(0, |a, b| a | b);
    let words: Vec<&str> = nonos_dev::WORDS.iter().map(|(w, _)| *w).collect();
    assert_eq!(capabilities(all), words);
    assert!(capabilities(0).is_empty());
    let run = nonos_dev::bits_of("run").unwrap();
    assert_eq!(capabilities(run | (run >> 63)), ["run"], "a part of a phrase is not the phrase");
}
