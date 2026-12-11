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

//! The rules of the store: the highest rank per listing id, a tombstone that
//! delists, expiry, and the limit of each publisher.

mod common;

use common::{DAY, NOW};
use world_record::store::{Applied, Store};
use world_record::testing::Signer;
use world_record::Error;

#[test]
fn a_higher_seq_replaces_and_an_equal_or_lower_one_is_stale() {
    let s = Signer::new(1);
    let mut st = Store::new();
    assert!(matches!(st.apply(s.listing("a", 2, NOW + DAY), NOW), Ok(Applied::Listing(_))));
    assert_eq!(st.apply(s.listing("a", 2, NOW + DAY), NOW).err(), Some(Error::Stale));
    assert_eq!(st.apply(s.listing("a", 1, NOW + DAY), NOW).err(), Some(Error::Stale));
    assert!(st.apply(s.listing("a", 3, NOW + DAY), NOW).is_ok());
    assert_eq!(st.listings().count(), 1);
}

#[test]
fn a_tombstone_delists_and_only_a_higher_seq_lists_again() {
    let s = Signer::new(1);
    let mut st = Store::new();
    st.apply(s.listing("a", 2, NOW + DAY), NOW).unwrap();
    assert!(matches!(st.apply(s.tombstone("a", 2, NOW + DAY), NOW), Ok(Applied::Tombstone(_))), "equal seq: the tombstone outranks");
    assert_eq!(st.listings().count(), 0);
    assert_eq!(st.apply(s.listing("a", 2, NOW + DAY), NOW).err(), Some(Error::Delisted));
    assert_eq!(st.apply(s.listing("a", 1, NOW + DAY), NOW).err(), Some(Error::Delisted));
    assert!(st.apply(s.listing("a", 3, NOW + DAY), NOW).is_ok());
    assert_eq!(st.listings().count(), 1);
}

#[test]
fn records_past_their_expiry_are_dropped() {
    let s = Signer::new(1);
    let mut st = Store::new();
    st.apply(s.listing("a", 1, NOW + 10), NOW).unwrap();
    st.apply(s.listing("b", 1, NOW + DAY), NOW).unwrap();
    st.apply(s.hello(1, NOW + 10), NOW).unwrap();
    st.expire(NOW + 10);
    assert_eq!(st.listings().count(), 1);
    assert!(st.hello(&s.publisher.ed25519).is_none());
}

#[test]
fn a_publisher_holds_at_most_64_listings() {
    let s = Signer::new(1);
    let mut st = Store::new();
    for i in 0..64 {
        st.apply(s.listing(&format!("app{i}"), 1, NOW + DAY), NOW).unwrap();
    }
    assert_eq!(st.apply(s.listing("app64", 1, NOW + DAY), NOW).err(), Some(Error::Limit));
    assert!(st.apply(s.listing("app0", 2, NOW + DAY), NOW).is_ok(), "an update is not a new listing");
    assert!(st.apply(Signer::new(2).listing("app64", 1, NOW + DAY), NOW).is_ok(), "another publisher's own limit");
}
