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
//! A release the chain names joins its local listing only when the listing
//! key signed it, it is new to the listing, and it claims no validation.

use nonos_marketplace_abi::{release_signing_bytes, CapsuleRelease, ValidationStatus};

use crate::ingest::load_local;
use crate::market_store::{NotFollowed, Store};

use super::signer::{local_blob, local_index, sign, Signer, DEV};

const ID: &str = "community.hello";

fn held() -> Store {
    let mut store = Store::empty();
    let v = load_local(&local_blob(local_index(ID, DEV)), &Signer).ok().expect("read");
    assert_eq!(store.keep_local(v), Ok(()));
    store
}

fn next(key: [u8; 32]) -> CapsuleRelease {
    let mut r = local_index(ID, DEV).entries[0].releases[0].clone();
    r.release_id = String::from("9.9.9");
    r.publisher_signature = sign(&key, &release_signing_bytes(&r)).to_vec();
    r
}

fn releases(store: &Store) -> Vec<String> {
    let a = store.holding(ID).expect("held");
    a.index.entries[0].releases.iter().map(|r| r.release_id.clone()).collect()
}

#[test]
fn a_release_the_listing_key_signed_joins_it_as_signed() {
    let mut store = held();
    let before = releases(&store).len();
    assert_eq!(store.follow_release(ID, next(DEV), &Signer), Ok(()));
    let ids = releases(&store);
    assert_eq!(ids.len(), before + 1);
    assert_eq!(ids.last().map(String::as_str), Some("9.9.9"));
    let a = store.holding(ID).expect("held");
    assert!(a.publisher_signature_verified(0, before));
    assert!(!a.signature_verified, "a followed release vouches for nothing");
}

#[test]
fn a_release_another_key_signed_is_refused() {
    let mut store = held();
    let before = releases(&store);
    assert_eq!(store.follow_release(ID, next([0x55; 32]), &Signer), Err(NotFollowed::Refused));
    assert_eq!(releases(&store), before);
}

#[test]
fn a_release_claiming_a_validation_is_refused() {
    let mut store = held();
    let mut r = next(DEV);
    r.validation.status = ValidationStatus::Validated;
    r.publisher_signature = sign(&DEV, &release_signing_bytes(&r)).to_vec();
    assert_eq!(store.follow_release(ID, r, &Signer), Err(NotFollowed::Refused));
}

#[test]
fn a_release_id_the_listing_holds_is_not_added_twice() {
    let mut store = held();
    assert_eq!(store.follow_release(ID, next(DEV), &Signer), Ok(()));
    assert_eq!(store.follow_release(ID, next(DEV), &Signer), Err(NotFollowed::Held));
}

#[test]
fn a_listing_not_published_here_is_not_followed() {
    let mut store = held();
    let r = next(DEV);
    assert_eq!(store.follow_release("community.absent", r, &Signer), Err(NotFollowed::NoListing));
}

#[test]
fn a_release_of_a_trusted_key_is_vouched_for() {
    let mut store = held();
    assert_eq!(store.trust(DEV), Ok(()));
    assert_eq!(store.follow_release(ID, next(DEV), &Signer), Ok(()));
    let a = store.holding(ID).expect("held");
    let last = a.index.entries[0].releases.last().expect("a release");
    assert!(last.validation.status == ValidationStatus::Validated);
}
