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

//! A staged run claimed from its own promise (allocator/keeping.rs,
//! `claim_promised`): the frames of the promise are not counted twice, so the
//! reserve is kept once beyond the other promises, and a claim asking more
//! than is promised is refused. And the free of a run the stage books zeroed
//! (allocator/reported.rs, `free_zeroed_reported`): one hold, no zeroing.

use super::alloc_support::{Host, Map};
use super::allocator::{claim_keeping, claim_promised, free_zeroed_reported, take_zeroed};
use super::allocator::{FreeReport, RUN_MAX};
use super::error::PhysAllocError;
use super::quarantine;

#[test]
fn a_claim_from_its_promise_keeps_the_reserve_once_beyond_the_others() {
    for others in 0..=4usize {
        for pages in 1..=4usize {
            for reserve in 0..=6usize {
                let mut m = Map::new(10);
                m.promised = others + pages;
                let got = claim_promised(&mut Host::new(&mut m), pages, reserve);
                let fits = others + pages + reserve <= 10;
                assert_eq!(got.is_ok(), fits, "{others} others, {pages} pages, {reserve} kept");
                assert_eq!(m.promised, others + pages, "the promise is its holder to give back");
                assert_eq!(m.recount(), if fits { 10 - pages } else { 10 });
            }
        }
    }
}

#[test]
fn counting_the_promise_twice_would_refuse_what_the_reserve_allows() {
    let mut m = Map::new(10);
    m.promised = 4;
    assert!(claim_keeping(&mut Host::new(&mut m), 4, 2, 2).is_err(), "counted twice");
    assert!(claim_promised(&mut Host::new(&mut m), 4, 6).is_ok(), "kept once, to the frame");
}

#[test]
fn a_claim_asking_more_than_is_promised_is_refused() {
    let mut m = Map::new(16);
    m.promised = 3;
    let got = claim_promised(&mut Host::new(&mut m), 4, 0);
    assert_eq!((got, m.recount()), (Err(PhysAllocError::OutOfMemory), 16));
}

#[test]
fn a_run_the_books_zeroed_is_freed_in_one_hold_with_no_zeroing() {
    quarantine::clear();
    let mut m = Map::of(&[true; 32]);
    let _ = take_zeroed();
    let mut h = Host::new(&mut m);
    assert_eq!(free_zeroed_reported(&mut h, Map::addr(0), 32), FreeReport::Freed);
    assert_eq!((h.holds, take_zeroed().len()), (1, 0));
    assert_eq!(h.m.recount(), 32);
}

#[test]
fn a_zeroed_free_refuses_as_free_contiguous_does_and_past_run_max() {
    quarantine::clear();
    let mut m = Map::new(32);
    let got = free_zeroed_reported(&mut Host::new(&mut m), Map::addr(0), 8);
    assert_eq!(got, FreeReport::Refused(PhysAllocError::DoubleFree));
    let mut m = Map::of(&[true; 8]);
    let got = free_zeroed_reported(&mut Host::new(&mut m), Map::addr(0), 16);
    assert_eq!(got, FreeReport::Refused(PhysAllocError::RangeBeyondManaged));
    let mut h = Host::new(&mut m);
    let got = free_zeroed_reported(&mut h, Map::addr(0), RUN_MAX + 1);
    assert_eq!((got, h.holds), (FreeReport::Refused(PhysAllocError::RunTooLong), 0));
}

#[test]
fn a_zeroed_run_a_device_may_reach_is_kept_whole() {
    quarantine::clear();
    let mut m = Map::of(&[true; 16]);
    quarantine::hold(Map::addr(4), 4096);
    let got = free_zeroed_reported(&mut Host::new(&mut m), Map::addr(0), 16);
    assert_eq!((got, m.recount()), (FreeReport::Kept, 0));
    quarantine::clear();
}

#[test]
fn a_zeroed_run_kept_by_a_lend_is_zeroed_again_when_the_lend_ends() {
    quarantine::clear();
    let mut m = Map::of(&[true; 16]);
    quarantine::hold_lent(Map::addr(0), 16 * 4096);
    let got = free_zeroed_reported(&mut Host::new(&mut m), Map::addr(0), 16);
    let due = quarantine::release_lent(Map::addr(0), 16 * 4096);
    assert_eq!((got, due.len()), (FreeReport::Kept, 1));
    assert!(due.iter().all(|f| f.run && f.zero), "a device may have written it");
    quarantine::clear();
}
