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

//! The store followed on mainnet data from a pinned checkpoint, through two
//! committee rotations, to a signed head and its execution state root.

mod common;

use common::{bootstrapped, finality, hex32, updates, walked, BOOTSTRAP, CHECKPOINT};
use nonos_beacon_light::{parse_bootstrap, period, LightError, Store};

#[test]
fn bootstrap_at_the_pinned_root_starts_in_its_period() {
    let store = bootstrapped();
    assert_eq!(store.finalized().beacon.slot, 15_867_904);
    assert_eq!(store.finalized().beacon.root(), CHECKPOINT);
    assert_eq!(period(store.finalized().beacon.slot), 1937);
}

#[test]
fn bootstrap_for_another_root_is_refused() {
    let mut other = CHECKPOINT;
    other[31] ^= 1;
    let got = Store::bootstrap(&other, parse_bootstrap(BOOTSTRAP).unwrap());
    assert_eq!(got.err(), Some(LightError::Branch));
}

#[test]
fn signed_updates_rotate_two_committees() {
    let store = walked();
    assert_eq!(store.finalized().beacon.slot, 15_884_320);
    assert_eq!(period(store.finalized().beacon.slot), 1939);
}

#[test]
fn walked_store_believes_the_signed_head_and_its_state_root() {
    let store = walked();
    let head = finality();
    let attested = store.attested(&head).unwrap();
    assert_eq!(attested.execution.block_number, 26_651_427);
    let root = hex32("a4476a357772cc62ea7c5b49db2b8ebad7727d72e1edd1e2352e6a094ed63495");
    assert_eq!(attested.execution.state_root, root);
}

#[test]
fn head_two_periods_ahead_of_the_checkpoint_is_refused() {
    assert_eq!(bootstrapped().attested(&finality()).err(), Some(LightError::Period));
}

#[test]
fn update_skipping_a_period_is_refused() {
    let mut store = bootstrapped();
    let last = updates().pop().unwrap();
    assert_eq!(store.apply(last).err(), Some(LightError::Period));
}

#[test]
fn update_applied_twice_is_refused() {
    let mut store = bootstrapped();
    let mut all = updates();
    let first = all.remove(0);
    store.apply(updates().remove(0)).unwrap();
    assert_eq!(store.apply(first).err(), Some(LightError::Order));
}

#[test]
fn update_at_the_finalized_slot_still_teaches_the_next_committee() {
    let root = hex32("901df6c26149db3fde68fb57023afa28076fb6751e58bf67c0e1ecee29c7c4d6");
    let boot = parse_bootstrap(include_bytes!("fixtures/bootstrap_15870336.json")).unwrap();
    let mut store = Store::bootstrap(&root, boot).unwrap();
    let mut all = updates();
    let at_same_slot = all.remove(0);
    assert_eq!(at_same_slot.finalized.beacon.slot, store.finalized().beacon.slot);
    store.apply(at_same_slot).unwrap();
    store.apply(all.remove(0)).unwrap();
    assert_eq!(store.finalized().beacon.slot, 15_876_128);
}
