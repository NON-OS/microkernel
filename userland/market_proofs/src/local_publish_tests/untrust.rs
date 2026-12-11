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
//! Stopping trusting a local developer key, to rotate it or because it is
//! lost: its listings are as if never vouched for, listed and not ready,
//! a listing of another key keeps its trust, and a key not trusted is no
//! change. A listing published under the key later is not vouched for.

use crate::market_store::Store;

use super::signer::DEV;
use super::trust::{gates, local, vouched};

const NEW: [u8; 32] = [0x77; 32];

#[test]
fn a_key_no_longer_trusted_vouches_for_nothing() {
    let mut store = Store::empty();
    assert_eq!(store.keep_local(local("community.hello", DEV)), Ok(()));
    assert_eq!(store.keep_local(local("community.other", NEW)), Ok(()));
    assert_eq!((store.trust(DEV), store.trust(NEW)), (Ok(()), Ok(())));
    assert!(store.untrust(&DEV));
    assert!(!store.trusts(&DEV) && store.trusts(&NEW));
    let held = store.holding("community.hello").expect("still listed");
    assert!(!vouched(held) && !held.built_here);
    assert_eq!(gates(held), (false, false), "not ready to install");
    let note = &held.index.entries[0].releases[0].validation.note;
    assert_eq!(note, "the person stopped trusting this developer key");
    assert!(vouched(store.holding("community.other").expect("held")), "the other key keeps it");
    assert_eq!(store.trusted_keys(), &[NEW]);
}

#[test]
fn a_key_not_trusted_is_no_change_and_later_listings_are_not_vouched() {
    let mut store = Store::empty();
    assert!(!store.untrust(&DEV), "never trusted");
    assert_eq!(store.trust(DEV), Ok(()));
    assert!(store.untrust(&DEV));
    assert!(!store.untrust(&DEV), "already untrusted");
    assert_eq!(store.keep_local(local("community.hello", DEV)), Ok(()));
    let held = store.holding("community.hello").expect("held");
    assert_eq!(gates(held), (false, false));
    assert_eq!(store.trust(DEV), Ok(()), "trusted again");
    assert!(vouched(store.holding("community.hello").expect("held")));
}
