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
//! The promise of the kernel (allocator/promised.rs) over a map: with
//! promises opened, taken from and given back in any order, and ordinary
//! frames taken between, `promised` is always the sum of what the open
//! promises have left, every frame taken is set in the map, and no count
//! is ever broken. A keeping claim refuses, in the hold that claims, frames
//! promised after its search found them.

use super::alloc_support::{Host, Map, Rng};
use super::allocator::{claim_keeping, Hold, Promise};
use super::types::{AllocatorState, Frame};

/// The lowest free frame, set: an ordinary allocation, as the kernel takes one.
fn lowest(s: &mut AllocatorState) -> Option<Frame> {
    let base = s.frame_start;
    let mut bits = s.bits()?;
    let i = (0..bits.len()).find(|&i| !bits.test(i))?;
    bits.set(i);
    Some(Frame::new(base + i as u64 * 4096))
}

#[test]
fn promised_is_the_sum_left_by_the_open_promises_after_every_step() {
    let mut r = Rng(0x2545_F491_4F6C_DD1D);
    for _ in 0..200 {
        let mut m = Map::new(64);
        let mut open: Vec<(Promise, usize)> = Vec::new();
        for _ in 0..40 {
            let mut h = Host::new(&mut m);
            match r.below(5) {
                0 => {
                    let pages = r.below(12);
                    if let Some(p) = Promise::make(&mut h, pages, r.below(4)) {
                        open.push((p, pages));
                    }
                }
                1 | 2 if !open.is_empty() => {
                    let at = r.below(open.len());
                    let (p, left) = &mut open[at];
                    let (frame, broken) = p.take(&mut h, lowest);
                    assert!(!broken);
                    if frame.is_some() {
                        *left -= 1;
                    } else {
                        assert!(*left == 0 || h.m.s.free_frames() == 0);
                    }
                }
                3 if !open.is_empty() => {
                    let (mut p, _) = open.swap_remove(r.below(open.len()));
                    assert!(!p.give_back(&mut h));
                }
                _ => drop(h.hold(lowest)),
            }
            drop(h);
            let left: usize = open.iter().map(|o| o.1).sum();
            assert_eq!(m.promised, left, "the count drifted from the open promises");
            assert_eq!(m.recount(), m.s.free_frames());
        }
    }
}

#[test]
fn a_promise_takes_no_more_than_it_holds_and_a_broken_count_is_reported() {
    let mut m = Map::new(8);
    let mut p = Promise::make(&mut Host::new(&mut m), 2, 0).expect("two");
    assert!(p.take(&mut Host::new(&mut m), lowest).0.is_some());
    assert!(p.take(&mut Host::new(&mut m), lowest).0.is_some());
    assert!(p.take(&mut Host::new(&mut m), lowest).0.is_none(), "a third frame is none of it");
    assert_eq!((m.promised, m.recount()), (0, 6));
    let mut q = Promise::make(&mut Host::new(&mut m), 3, 0).expect("three");
    m.promised = 1;
    assert!(q.give_back(&mut Host::new(&mut m)), "below the promise: reported");
    assert_eq!(m.promised, 0, "kept at 0, never wrapped");
}

#[test]
fn a_take_that_finds_no_frame_keeps_the_frame_promised_until_it_is_given_back() {
    let mut m = Map::new(4);
    let mut p = Promise::make(&mut Host::new(&mut m), 3, 0).expect("three of four");
    (0..4).for_each(|_| assert!(Host::new(&mut m).hold(lowest).is_some()));
    assert!(p.take(&mut Host::new(&mut m), lowest).0.is_none(), "no frame free");
    assert_eq!(m.promised, 3, "nothing taken, nothing off the count");
    assert!(!p.give_back(&mut Host::new(&mut m)));
    assert_eq!(m.promised, 0);
}

#[test]
fn frames_promised_between_the_search_and_the_claim_are_refused_in_the_claim() {
    let mut m = Map::new(10);
    let got = {
        let mut h = Host::new(&mut m);
        // Hold 1 is the search stretch; another CPU promises 3 frames
        // before hold 2, the claim, while the lock is let go.
        h.meddle = Box::new(|hold, map| {
            if hold == 2 {
                map.promised = 3;
            }
        });
        claim_keeping(&mut h, 6, 0, 2)
    };
    assert!(got.is_err(), "6 + 2 kept + 3 promised > 10");
    assert_eq!(m.recount(), 10, "nothing set");
}
