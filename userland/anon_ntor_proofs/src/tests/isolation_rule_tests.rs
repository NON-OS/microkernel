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

//! The isolation rule and the key a caller's tag becomes.

use crate::circuit::isolation::{bind, may_ride, Isolation, NO_TAG};
use crate::circuit::isolation_tag::key;
use crate::circuit::spare::{build, SPARE};

#[test]
fn an_unbound_circuit_takes_any_key_and_a_bound_one_only_its_own() {
    let (a, b) = (Isolation::of_pid(1), Isolation::of_pid(2));
    assert!(may_ride(None, a) && may_ride(None, b));
    assert!(may_ride(Some(a), a));
    assert!(!may_ride(Some(a), b));
}

#[test]
fn binding_keeps_the_first_key_and_refuses_another() {
    let (a, b) = (Isolation::of_pid(1), Isolation::of_pid(2));
    let mut bound = None;
    assert!(bind(&mut bound, a));
    assert_eq!(bound, Some(a));
    assert!(bind(&mut bound, a), "the same key again");
    assert!(!bind(&mut bound, b), "never another");
    assert_eq!(bound, Some(a), "and the key is not replaced");
}

#[test]
fn spares_are_built_ahead_and_the_rest_only_for_a_waiting_stream() {
    assert!(build(0, 0, false, 8));
    assert!(build(1, SPARE - 1, false, 8));
    assert!(!build(2, SPARE, false, 8), "enough spares and nothing waits");
    assert!(build(5, SPARE, true, 8), "a stream waits");
    assert!(!build(8, 0, true, 8), "never past the cap");
}

#[test]
fn a_tag_divides_one_callers_streams_and_never_joins_two_callers() {
    assert_eq!(key(9, b""), Isolation::of_pid(9), "no tag is the pid alone");
    assert_eq!(key(9, b"site.example").tag, key(9, b"site.example").tag, "a tag is stable");
    assert_ne!(key(9, b"site.example"), key(9, b"other.example"));
    assert_ne!(key(9, b"site.example"), key(10, b"site.example"), "the pid is always half the key");
    assert_ne!(key(9, b"x").tag, NO_TAG, "a given tag is never the empty one");
    /* The domain is part of the hash: not the bare SHA-256 of the tag. */
    let bare = crate::crypto::sha256_software(b"x");
    assert_ne!(&key(9, b"x").tag[..], &bare[..16]);
}

#[test]
fn a_circuit_of_one_tag_refuses_the_same_callers_other_tag() {
    let (site, other) = (key(9, b"site.example"), key(9, b"other.example"));
    assert!(!may_ride(Some(site), other), "one caller, two sites, two circuits");
    let mut bound = Some(site);
    assert!(!bind(&mut bound, other));
    assert_eq!(bound, Some(site));
}
