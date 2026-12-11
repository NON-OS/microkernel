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

//! The store keeps local indexes beside the operator catalogue: a listing id
//! in one source only, replaced only by the key that published it, and at
//! most sixteen local indexes.

use crate::ingest::{load_local, Verified};
use crate::market_store::{Accepted, NotKept, Store};
use crate::release_tests::index;

use super::signer::{local_blob, local_index, Signer, DEV};

fn local(id: &str, key: [u8; 32]) -> Verified {
    load_local(&local_blob(local_index(id, key)), &Signer).ok().expect("read")
}

fn with_catalogue() -> Store {
    let mut store = Store::empty();
    let mut catalogue = index();
    catalogue.entries[0].listing_id = String::from("community.taken");
    let releases = catalogue.entries.iter().map(|e| e.releases.len()).sum();
    store.install(catalogue, true, vec![true; releases]);
    store
}

fn ids(store: &Store) -> Vec<String> {
    store.sources().flat_map(|a| a.index.entries.iter().map(|e| e.listing_id.clone())).collect()
}

#[test]
fn a_local_listing_is_kept_after_the_catalogue_and_found_by_id() {
    let mut store = with_catalogue();
    let catalogue = ids(&store);
    assert_eq!(store.keep_local(local("community.hello", DEV)), Ok(()));
    let mut want = catalogue.clone();
    want.push(String::from("community.hello"));
    assert_eq!(ids(&store), want, "the operator catalogue is listed first");
    let held: &Accepted = store.holding("community.hello").expect("held");
    assert!(!held.signature_verified);
    assert!(store.holding(&catalogue[0]).expect("held").signature_verified);
    assert!(store.holding("community.absent").is_none());
}

#[test]
fn the_same_key_replaces_its_listing() {
    let mut store = Store::empty();
    assert_eq!(store.keep_local(local("community.hello", DEV)), Ok(()));
    let kept = store.holding("community.hello").expect("held").index.serial;
    let mut replay = local("community.hello", DEV);
    replay.index.serial = kept;
    assert_eq!(store.keep_local(replay), Err(NotKept::Stale), "no replay of the same serial");
    let mut again = local("community.hello", DEV);
    again.index.serial = kept + 99;
    assert_eq!(store.keep_local(again), Ok(()));
    assert_eq!(ids(&store), vec![String::from("community.hello")]);
    assert_eq!(store.holding("community.hello").expect("held").index.serial, kept + 99);
}

#[test]
fn an_id_the_catalogue_or_another_key_holds_is_refused() {
    let mut store = with_catalogue();
    let taken = ids(&store)[0].clone();
    assert_eq!(store.keep_local(local(&taken, DEV)), Err(NotKept::Held));
    assert_eq!(store.keep_local(local("community.hello", DEV)), Ok(()));
    assert_eq!(store.keep_local(local("community.hello", [0x55; 32])), Err(NotKept::Held));
    assert_eq!(store.holding("community.hello").expect("held").index.operator_pubkey, DEV);
}

#[test]
fn a_seventeenth_local_index_is_refused() {
    let mut store = Store::empty();
    for n in 0..16 {
        assert_eq!(store.keep_local(local(&format!("community.app{n}"), DEV)), Ok(()));
    }
    assert_eq!(store.keep_local(local("community.app16", DEV)), Err(NotKept::Full));
    let mut newer = local("community.app3", DEV);
    newer.index.serial += 1;
    assert_eq!(store.keep_local(newer), Ok(()), "a kept id is still replaced");
}
