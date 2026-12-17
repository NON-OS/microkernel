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

//! Trusting a local developer key: its local listings count as signed and
//! as validated by the person on this machine, before or after they are
//! published; every other gate still decides, and another key gains nothing.

use nonos_market_proto::LOCAL_VALIDATOR;
use nonos_marketplace_abi::ValidationStatus;

use crate::ingest::{load_local, Verified};
use crate::install_ready::checks::evaluate;
use crate::install_ready::trust::Trust;
use crate::market_store::{Accepted, NotKept, Store};

use super::signer::{local_blob, local_index, Signer, DEV};

pub(super) fn local(id: &str, key: [u8; 32]) -> Verified {
    load_local(&local_blob(local_index(id, key)), &Signer).ok().expect("read")
}

/// The operator signature and validation gates of the first release.
pub(super) fn gates(a: &Accepted) -> (bool, bool) {
    let entry = &a.index.entries[0];
    let r = evaluate(
        Trust::signed(a.signature_verified, &entry.releases[0]),
        &entry.listing_id,
        &entry.releases[0],
        true,
        false,
        a.built_here,
    );
    (r.index_signature_valid, r.validation_passed)
}

pub(super) fn vouched(a: &Accepted) -> bool {
    let releases = a.index.entries.iter().flat_map(|e| e.releases.iter());
    a.signature_verified
        && releases.into_iter().all(|r| {
            r.validation.status == ValidationStatus::Validated
                && r.validation.validator_id == LOCAL_VALIDATOR
        })
}

#[test]
fn trusting_a_key_vouches_for_its_listing() {
    let mut store = Store::empty();
    assert_eq!(store.keep_local(local("community.hello", DEV)), Ok(()));
    assert_eq!(gates(store.holding("community.hello").expect("held")), (false, false));
    assert_eq!(store.trust(DEV), Ok(()));
    let held = store.holding("community.hello").expect("held");
    assert!(vouched(held));
    assert_eq!(gates(held), (true, true));
}

#[test]
fn a_listing_published_after_the_trust_is_vouched_for() {
    let mut store = Store::empty();
    assert_eq!(store.trust(DEV), Ok(()));
    assert!(store.trusts(&DEV));
    assert_eq!(store.keep_local(local("community.later", DEV)), Ok(()));
    assert!(vouched(store.holding("community.later").expect("held")));
}

#[test]
fn another_key_gains_nothing_from_the_trust() {
    let mut store = Store::empty();
    let other = [0x55; 32];
    assert_eq!(store.keep_local(local("community.theirs", other)), Ok(()));
    assert_eq!(store.trust(DEV), Ok(()));
    assert!(!store.trusts(&other));
    let held = store.holding("community.theirs").expect("held");
    assert!(!vouched(held));
    assert_eq!(gates(held), (false, false));
}

#[test]
fn a_seventeenth_trusted_key_is_refused_and_a_repeat_is_not() {
    let mut store = Store::empty();
    for n in 0..16u8 {
        assert_eq!(store.trust([n; 32]), Ok(()));
    }
    assert_eq!(store.trust([3; 32]), Ok(()), "a key trusted already");
    assert_eq!(store.trust([99; 32]), Err(NotKept::Full));
}
