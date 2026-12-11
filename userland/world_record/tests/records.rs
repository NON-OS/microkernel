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

//! Records decode only within their bounds and are taken only with both
//! signatures, an expiry inside the life of their kind, and a listing id that is
//! those of their publisher.

use world_record::decode::decode;
use world_record::layout::{HEAD, LISTING_LIFE_MS, RECORD_MAX};
use world_record::testing::Signer;
use world_record::verify::verify;
use world_record::{Body, Error, Kind};

const NOW: u64 = 1_800_000_000_000;
const DAY: u64 = 24 * 3_600_000;

#[test]
fn each_kind_round_trips_and_verifies() {
    let s = Signer::new(1);
    for (bytes, kind) in [
        (s.hello(1, NOW + DAY), Kind::Hello),
        (s.listing("linux.qwenchat", 1, NOW + DAY), Kind::Listing),
        (s.tombstone("linux.qwenchat", 2, NOW + DAY), Kind::Tombstone),
    ] {
        let r = verify(&bytes, NOW).unwrap();
        assert_eq!((r.kind(), r.publisher.clone()), (kind, s.publisher.clone()));
        assert_eq!(decode(&bytes).unwrap().0, r);
    }
}

#[test]
fn a_flip_in_the_signed_part_or_either_signature_is_refused() {
    let s = Signer::new(1);
    let bytes = s.listing("linux.qwenchat", 3, NOW + DAY);
    for at in [8, 40, 1000, HEAD - 20, HEAD - 12, HEAD + 70, bytes.len() - 4000, bytes.len() - 1] {
        let mut bad = bytes.clone();
        bad[at] ^= 1;
        assert!(verify(&bad, NOW).is_err(), "byte {at}");
    }
    let mut seq = bytes.clone();
    seq[8 + 32 + 1952] ^= 1;
    assert_eq!(verify(&seq, NOW).err(), Some(Error::Signature), "the seq is signed");
    let other = Signer::new(2);
    let mut swapped = bytes.clone();
    swapped[8..40].copy_from_slice(&other.publisher.ed25519);
    assert_eq!(verify(&swapped, NOW).err(), Some(Error::Signature), "another key over the same body");
}

#[test]
fn expiry_is_held_to_now_and_to_the_kinds_life() {
    let s = Signer::new(1);
    assert_eq!(verify(&s.listing("a", 1, NOW), NOW).err(), Some(Error::Expired), "at now");
    assert_eq!(verify(&s.listing("a", 1, NOW + LISTING_LIFE_MS + 1), NOW).err(), Some(Error::Expired));
    assert!(verify(&s.listing("a", 1, NOW + LISTING_LIFE_MS), NOW).is_ok());
    assert_eq!(verify(&s.hello(1, NOW + 2 * DAY), NOW).err(), Some(Error::Expired), "a HELLO lives a day");
}

#[test]
fn a_listing_id_not_the_publishers_is_refused() {
    let (s, other) = (Signer::new(1), Signer::new(2));
    let theirs = world_record::listing_id::listing_id(&other.publisher.ed25519, "linux.qwenchat");
    let body = Body::Tombstone { app_id: "linux.qwenchat".into(), listing_id: theirs };
    assert_eq!(verify(&s.sign(1, NOW + DAY, body), NOW).err(), Some(Error::ListingId));
    let bad_app = Body::Tombstone { app_id: "Linux Qwen".into(), listing_id: theirs };
    assert_eq!(verify(&s.sign(1, NOW + DAY, bad_app), NOW).err(), Some(Error::Bounds));
}

#[test]
fn bytes_that_end_early_or_run_long_are_refused() {
    let bytes = Signer::new(1).hello(1, NOW + DAY);
    for n in [0, 3, 8, HEAD - 1, HEAD + 10, bytes.len() - 1] {
        assert_eq!(decode(&bytes[..n]).err(), Some(Error::Length), "{n} bytes");
    }
    let mut long = bytes.clone();
    long.push(0);
    assert_eq!(decode(&long).err(), Some(Error::Length));
    assert_eq!(decode(&vec![0; RECORD_MAX + 1]).err(), Some(Error::Length));
    let mut magic = bytes;
    magic[0] = b'X';
    assert_eq!(decode(&magic).err(), Some(Error::Shape));
}
