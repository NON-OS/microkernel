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

//! A beacon node that changes what it sends: each change to a signed update
//! is refused, so the store never follows it.

mod common;

use common::{bootstrapped, finality, hex32, updates, walked, BOOTSTRAP, CHECKPOINT};
use nonos_beacon_light::{parse_bootstrap, LightError, Store, Update, QUORUM};

fn head_after(change: impl FnOnce(&mut Update)) -> Option<LightError> {
    let mut u = finality();
    change(&mut u);
    walked().attested(&u).err()
}

fn first_after(change: impl FnOnce(&mut Update)) -> Option<LightError> {
    let mut u = updates().remove(0);
    change(&mut u);
    bootstrapped().apply(u).err()
}

#[test]
fn changed_signature_is_refused() {
    assert_eq!(head_after(|u| u.aggregate.signature[95] ^= 1), Some(LightError::Signature));
}

#[test]
fn attested_header_changed_where_no_branch_reaches_is_refused() {
    assert_eq!(head_after(|u| u.attested.beacon.proposer_index += 1), Some(LightError::Signature));
}

#[test]
fn one_signer_short_of_two_thirds_is_refused() {
    assert_eq!(QUORUM, 342);
    let short = head_after(|u| {
        u.aggregate.bits = [0; 64];
        for i in 0..QUORUM - 1 {
            u.aggregate.bits[i / 8] |= 1 << (i % 8);
        }
    });
    assert_eq!(short, Some(LightError::Quorum));
}

#[test]
fn changed_execution_state_root_is_refused() {
    let root = hex32("00000000000000000000000000000000000000000000000000000000000000ff");
    assert_eq!(head_after(|u| u.attested.execution.state_root = root), Some(LightError::Branch));
}

#[test]
fn changed_finalized_header_is_refused() {
    assert_eq!(head_after(|u| u.finalized.beacon.proposer_index += 1), Some(LightError::Branch));
}

#[test]
fn next_committee_with_a_swapped_key_is_refused() {
    let swapped = first_after(|u| {
        let (c, _) = u.next.as_mut().unwrap();
        c.pubkeys.swap(0, 1);
    });
    assert_eq!(swapped, Some(LightError::Branch));
}

#[test]
fn signature_slot_before_the_attested_slot_is_refused() {
    let early = first_after(|u| u.aggregate.signature_slot = u.attested.beacon.slot);
    assert_eq!(early, Some(LightError::Order));
}

#[test]
fn bootstrap_with_a_swapped_committee_key_is_refused() {
    let mut b = parse_bootstrap(BOOTSTRAP).unwrap();
    b.committee.pubkeys.swap(3, 4);
    assert_eq!(Store::bootstrap(&CHECKPOINT, b).err(), Some(LightError::Branch));
}
