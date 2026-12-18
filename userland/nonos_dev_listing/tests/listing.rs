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
//! The proposal nonos dev publish hands the key holder, read back with the
//! market decoder, and the entry fields the market shows.

#[path = "support/app.rs"]
mod common;

use common::{built, MANIFEST, PROGRAM, RECEIPT, ROOT, TAG, TRAILER};
use nonos_dev_listing::{capabilities, proposal, APP_PREFIX, ARCH};
use nonos_marketplace_abi::{commerce_hash_input, decode_entry_document, PriceKind, SettleMode};

#[test]
fn the_proposal_reads_back_as_the_market_reads_it() {
    let m = nonos_dev::parse(MANIFEST).unwrap();
    let e = decode_entry_document(&proposal(&built(&m), [5; 32])).unwrap();
    let r = &e.releases[0];
    assert_eq!(e.listing_id, format!("{APP_PREFIX}app-name"));
    assert_eq!((e.name.as_str(), e.publisher_pubkey), ("app-name", [5; 32]));
    assert!(matches!(e.price.kind, PriceKind::Free));
    let c = e.commerce.as_ref().unwrap();
    assert!(c.settle_mode == SettleMode::Free && c.payee == [0; 20] && c.unit_price == 0);
    let hash = *blake3::hash(&commerce_hash_input(c)).as_bytes();
    assert_eq!(r.ext.as_ref().unwrap().commerce_hash, hash, "the release binds the free block");
    assert_eq!(r.package_hash, *blake3::hash(PROGRAM).as_bytes());
    assert_eq!(r.manifest_hash, *blake3::hash(MANIFEST).as_bytes());
    assert_eq!(e.capsule_id, r.package_hash);
    assert_eq!(r.package_url, "local:app-name/out/app-name", "the app folder alone");
    assert_eq!(r.supported_arches, [ARCH]);
    assert_eq!(r.required_capabilities, ["run", "talk to system services", "keep its own files"]);
    assert_eq!(r.zk_trailer_hash, *blake3::hash(TRAILER).as_bytes(), "the trailer it carries");
    let anchors = &r.ext.as_ref().unwrap().proof_anchors;
    assert_eq!(anchors[0], [7; 32], "anchor 0 is the recipe digest");
    assert_eq!(anchors[1], *blake3::hash(TAG).as_bytes(), "anchor 1 is the start tag");
    assert_eq!(anchors[2], ROOT, "anchor 2 is the developer root");
    assert_eq!(anchors[3], *blake3::hash(RECEIPT).as_bytes(), "anchor 3 is the receipt");
    assert_eq!(anchors.len(), 4);
    assert!(r.publisher_signature.is_empty(), "the key holder signs it");
    assert_eq!(e.releases.len(), 1);
}

#[test]
fn capabilities_are_the_manifest_words_in_table_order() {
    let all: u64 = nonos_dev::WORDS.iter().map(|(_, b)| *b).fold(0, |a, b| a | b);
    let words: Vec<&str> = nonos_dev::WORDS.iter().map(|(w, _)| *w).collect();
    assert_eq!(capabilities(all), words);
    assert!(capabilities(0).is_empty());
    let run = nonos_dev::bits_of("run").unwrap();
    let one_half = run & run.wrapping_neg();
    assert!(capabilities(one_half).is_empty(), "a part of a phrase is not the phrase");
}

#[test]
fn the_key_id_is_blake3_of_the_public_key() {
    assert_eq!(nonos_dev_listing::key_id(&[5; 32]), *blake3::hash(&[5; 32]).as_bytes());
}
