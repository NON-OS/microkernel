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
//! A proposal is sealed only when it is exactly what a build here makes
//! from its parts: anything a scripted Terminal might slip under an app
//! name the person approves (a price, a payee, another id, another place,
//! phrases or text no build writes) is refused, and nothing is signed.

#[path = "support/app.rs"]
mod common;

use common::{built, MANIFEST};
use nonos_dev_listing::{proposal, seal, Refusal};
use nonos_ed25519::{sign, KeyPair};
use nonos_marketplace_abi::{decode_entry_document, encode_entry_document, MarketplaceEntry};

fn key() -> KeyPair {
    KeyPair::from_seed([9; 32])
}

fn entry(k: &KeyPair) -> MarketplaceEntry {
    let d = proposal(&built(&nonos_dev::parse(MANIFEST).unwrap()), k.public);
    decode_entry_document(&d).unwrap()
}

fn refused(change: impl FnOnce(&mut MarketplaceEntry)) -> Result<Vec<u8>, Refusal> {
    let k = key();
    let mut e = entry(&k);
    change(&mut e);
    let mut asked = 0;
    let got = seal(&encode_entry_document(&e), k.public, 1, 0, |m| {
        asked += 1;
        sign(&k, m).to_bytes()
    });
    assert_eq!(asked, 0, "nothing signed for a refused proposal");
    got
}

#[test]
fn a_price_or_a_payee_is_refused() {
    assert_eq!(refused(|e| e.price.amount_atomic = 1), Err(Refusal::NotAsBuilt));
    assert_eq!(refused(|e| e.commerce.as_mut().unwrap().payee = [7; 20]), Err(Refusal::NotAsBuilt));
    assert_eq!(refused(|e| e.publisher_eth_address = [7; 20]), Err(Refusal::NotAsBuilt));
}

#[test]
fn an_id_or_place_other_than_the_name_is_refused() {
    assert_eq!(refused(|e| e.listing_id = "community.wallet".into()), Err(Refusal::NotAsBuilt));
    assert_eq!(
        refused(|e| e.releases[0].release_id = "app-name-0".into()),
        Err(Refusal::NotAsBuilt)
    );
    let place = "local:/home/nonos/clients/secret/out/app-name";
    assert_eq!(refused(|e| e.releases[0].package_url = place.into()), Err(Refusal::NotAsBuilt));
    assert_eq!(refused(|e| e.capsule_id = [1; 32]), Err(Refusal::NotAsBuilt));
}

fn caps(e: &mut MarketplaceEntry) -> &mut Vec<String> {
    &mut e.releases[0].required_capabilities
}

fn anchors(e: &mut MarketplaceEntry) -> &mut Vec<[u8; 32]> {
    &mut e.releases[0].ext.as_mut().unwrap().proof_anchors
}

#[test]
fn phrases_no_build_writes_are_refused() {
    assert_eq!(refused(|e| caps(e).push("rule the machine".into())), Err(Refusal::NotAsBuilt));
    assert_eq!(refused(|e| caps(e).reverse()), Err(Refusal::NotAsBuilt), "table order");
    assert_eq!(
        refused(|e| {
            let w = caps(e)[0].clone();
            caps(e).push(w)
        }),
        Err(Refusal::NotAsBuilt)
    );
}

#[test]
fn text_past_its_bound_or_not_printable_is_refused() {
    assert_eq!(refused(|e| e.description = "a\nb".into()), Err(Refusal::NotAsBuilt));
    assert_eq!(refused(|e| e.description = "x".repeat(281)), Err(Refusal::NotAsBuilt));
    assert_eq!(refused(|e| e.name = "App".into()), Err(Refusal::NotAsBuilt));
}

#[test]
fn proof_anchors_must_be_the_four_a_build_names() {
    assert_eq!(refused(|e| anchors(e).push([3; 32])), Err(Refusal::NotAsBuilt));
    assert_eq!(
        refused(|e| {
            anchors(e).pop();
        }),
        Err(Refusal::NotAsBuilt)
    );
    assert_eq!(refused(|e| e.releases[0].zk_trailer_hash = [0; 32]), Err(Refusal::NotAsBuilt));
    assert_eq!(refused(|e| anchors(e)[2] = [0; 32]), Err(Refusal::NotAsBuilt), "no root");
    assert_eq!(refused(|e| anchors(e)[3] = [0; 32]), Err(Refusal::NotAsBuilt), "no receipt");
}

#[test]
fn the_free_text_a_person_gives_is_sealed() {
    let k = key();
    let mut e = entry(&k);
    e.description = "a first app, in plain words".into();
    let got = seal(&encode_entry_document(&e), k.public, 1, 0, |m| sign(&k, m).to_bytes());
    assert!(got.is_ok());
}
