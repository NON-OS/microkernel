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

//! The book of hashes, the cache of chunks and the shelf over them: a chunk
//! is held only once checked, a refused bundle is never answered and keeps
//! no chunk, the other bundles are still served, and the cache drops the
//! chunk put longest ago.

use super::book::Look;
use super::cache::{Cache, SLOTS};
use super::checked::Checked;
use super::shelf::{Found, Refused, Shelf};

fn ok(bytes: Vec<u8>) -> Option<Checked> {
    Checked::of(bytes, |_| true)
}

fn held() -> Shelf<u8> {
    let mut s = Shelf::new(2);
    assert_eq!(
        (s.claim_hashes(0, 1, None), s.claim_hashes(1, 1, None)),
        (Look::Unread, Look::Unread)
    );
    assert_eq!(s.settle_hashes(0, Some(7)), Ok(7));
    assert_eq!(s.settle_hashes(1, Some(9)), Ok(9));
    s
}

#[test]
fn hashes_that_fail_refuse_their_bundle_alone() {
    let mut s: Shelf<u8> = Shelf::new(2);
    assert!(s.settle(1, 0, ok(vec![0])).is_err(), "a chunk before its hashes");
    assert_eq!(s.claim_hashes(0, 1, None), Look::Unread);
    assert_eq!(s.settle_hashes(0, None), Err(Refused { first: true }));
    assert_eq!(s.settle_hashes(0, Some(1)), Err(Refused { first: false }));
    assert_eq!(s.claim_hashes(0, 1, None), Look::Refused);
    assert_eq!(s.claim_hashes(1, 1, None), Look::Unread);
    s.release_hashes(1, 1);
    assert_eq!(s.claim_hashes(1, 1, None), Look::Unread, "a failed read held the claim");
    assert_eq!(s.claim_hashes(1, 2, None), Look::Reading(1));
    s.forget(1);
    assert_eq!(s.claim_hashes(1, 2, None), Look::Unread, "a dead reader held the claim");
    assert_eq!(s.settle_hashes(1, Some(4)), Ok(4), "the next caller could not read");
    assert_eq!(s.find(0, 0), Found::Refused);
    assert_eq!(s.find(1, 0), Found::Miss);
}

#[test]
fn a_chunk_is_held_only_after_its_check_passes_on_those_bytes() {
    let mut s = held();
    let r = s.settle(1, 4, ok(vec![1, 2, 3])).map(<[u8]>::to_vec);
    assert_eq!(r, Ok(vec![1, 2, 3]));
    assert_eq!(s.find(1, 4), Found::Hit(&[1, 2, 3]));
    assert_eq!(s.settle(0, 4, None), Err(Refused { first: true }));
    assert_eq!(s.find(0, 4), Found::Refused, "an unchecked chunk served");
    assert_eq!(s.find(1, 4), Found::Hit(&[1, 2, 3]), "the other bundle lost its chunk");
}

#[test]
fn a_refused_bundle_keeps_no_chunk_and_none_is_put_after() {
    let mut s = held();
    assert!(s.settle(0, 1, ok(vec![1])).is_ok());
    assert!(s.settle(0, 2, ok(vec![2])).is_ok());
    assert!(s.holds(0) && !s.holds(1));
    assert_eq!(s.settle(0, 3, None), Err(Refused { first: true }));
    assert_eq!(s.find(0, 1), Found::Refused);
    assert!(!s.holds(0), "a refused bundle kept its chunks");
    // A read that raced the refusal: checked bytes, still not held.
    assert_eq!(s.settle(0, 1, ok(vec![1])), Err(Refused { first: false }));
    assert!(!s.holds(0), "a chunk held after its bundle was refused");
    assert_eq!(s.settle_hashes(0, Some(7)), Err(Refused { first: false }));
    let mut fresh: Shelf<u8> = Shelf::new(1);
    let unread = fresh.settle(0, 0, ok(vec![1]));
    assert_eq!(unread, Err(Refused { first: false }), "a chunk held before its hashes");
    assert_eq!(fresh.find(0, 0), Found::Miss);
}

#[test]
fn the_cache_drops_the_chunk_put_longest_ago() {
    let mut c = Cache::new();
    for k in 0..SLOTS as u64 {
        assert_eq!(c.put(0, k, vec![k as u8]), [k as u8]);
    }
    assert_eq!(c.put(1, 0, vec![99]), [99]);
    assert_eq!(c.get(0, 0), None, "the oldest chunk stayed");
    assert_eq!(c.get(0, 1), Some(&[1u8][..]));
    assert_eq!(c.put(0, 5, vec![55]), [55], "a chunk put again");
    assert_eq!(c.get(0, 5), Some(&[55u8][..]), "the older copy answered");
    assert_eq!(c.put(2, 0, vec![2]), [2]);
    assert_eq!(c.get(0, 1), None, "a chunk put again was dropped as the oldest");
    assert_eq!(c.get(0, 2), Some(&[2u8][..]));
    c.forget(0);
    assert_eq!(c.get(0, 5), None);
    assert!(!c.holds(0) && c.holds(1) && c.holds(2));
    assert_eq!(c.get(1, 0), Some(&[99u8][..]));
    for k in 0..(4 * SLOTS) as u64 {
        c.put(3, k, vec![0]);
    }
    let kept = (0..(4 * SLOTS) as u64).filter(|&k| c.get(3, k).is_some()).count();
    assert_eq!(kept, SLOTS, "the cache grew past its bound");
}
