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

//! The claim that keeps a reserve (allocator/keeping.rs): no claim leaves fewer
//! than `FRAME_RESERVE + keep` frames free, the sum refuses on overflow, a
//! refused claim changes nothing, and an admitted one takes the highest run.

use super::alloc_support::{Host, Map, Rng};
use super::allocator::{admits, claim_keeping};
use super::quarantine;
use crate::memory::phys::error::PhysAllocError;

#[path = "../../../../../src/elf/loader/core/image_pages.rs"]
mod image_pages;

const RESERVE: usize = image_pages::FRAME_RESERVE as usize;

/// What the claim must answer: the highest run when the reserve holds.
fn expect(used: &[bool], pages: usize, floor: usize) -> Option<usize> {
    let free = used.iter().filter(|&&u| !u).count();
    if pages == 0 || pages + floor > free {
        return None;
    }
    (0..=used.len().checked_sub(pages)?).rev().find(|&i| used[i..i + pages].iter().all(|&u| !u))
}

#[test]
fn the_sum_admits_exactly_what_leaves_the_floor_and_refuses_on_overflow() {
    for free in 0..=40usize {
        for pages in 0..=40 {
            for floor in 0..=40 {
                assert_eq!(admits(free, 0, pages, floor), pages + floor <= free);
            }
        }
    }
    let max = usize::MAX;
    assert!(admits(max, 0, max, 0) && admits(max, 0, 0, max));
    assert!(!admits(max, 0, max, 1) && !admits(max, 0, 1, max) && !admits(max, 0, max, max));
    assert!(!admits(0, 0, 0, 1));
    for (pages, free) in [(0, 0), (1, 4_096), (1, 4_097), (65_536, 69_632), (65_537, 1 << 40)] {
        let loader = image_pages::image_admitted(pages, free);
        let within = pages <= image_pages::IMAGE_PAGES_MAX;
        assert_eq!(loader, within && admits(free as usize, 0, pages as usize, RESERVE));
    }
}

#[test]
fn every_claim_on_every_small_map_answers_as_the_rule_and_keeps_its_floor() {
    for len in 1..=7usize {
        for pattern in 0u32..(1 << len) {
            let used: Vec<bool> = (0..len).map(|i| pattern >> i & 1 == 1).collect();
            for (pages, reserve, keep) in (0..=len + 1)
                .flat_map(|p| (0..=3).flat_map(move |r| (0..=3).map(move |k| (p, r, k))))
            {
                let mut m = Map::of(&used);
                let got = claim_keeping(&mut Host::new(&mut m), pages, reserve, keep);
                match expect(&used, pages, reserve + keep) {
                    Some(i) => {
                        assert_eq!(got, Ok(Map::addr(i)), "{used:?} {pages} {reserve} {keep}");
                        assert!(m.s.free_frames() >= reserve + keep);
                    }
                    None => {
                        assert!(got.is_err(), "{used:?} {pages} {reserve} {keep}");
                        assert_eq!(m.used(), used);
                    }
                }
            }
        }
    }
}

#[test]
fn with_takes_between_no_keeping_claim_leaves_fewer_than_frame_reserve() {
    assert_eq!(RESERVE, 4_096);
    let mut r = Rng(0x5851_F42D_4C95_7F2D);
    for _ in 0..40 {
        let len = RESERVE + 1 + r.below(3 * RESERVE);
        let mut m = Map::new(len);
        for _ in 0..200 {
            let (i, n) = (r.below(len), 1 + r.below(RESERVE / 2));
            match r.below(4) {
                0 => (i..(i + n).min(len)).for_each(|j| m.set(j)),
                1 => (i..(i + n).min(len)).for_each(|j| m.clear(j)),
                _ => {
                    let keep = r.below(64);
                    let (before, used) = (m.s.free_frames(), m.used());
                    let got = claim_keeping(&mut Host::new(&mut m), n, RESERVE, keep);
                    if got.is_ok() {
                        assert!(m.s.free_frames() >= RESERVE + keep);
                        assert_eq!(m.s.free_frames() + n, before);
                    } else {
                        assert_eq!(m.used(), used);
                    }
                    assert_eq!(got.ok(), expect(&used, n, RESERVE + keep).map(Map::addr));
                }
            }
        }
    }
}

#[test]
fn a_floor_that_overflows_or_no_pages_is_refused_before_any_hold() {
    let mut m = Map::new(64);
    let mut h = Host::new(&mut m);
    assert_eq!(claim_keeping(&mut h, 1, usize::MAX, 1), Err(PhysAllocError::OutOfMemory));
    assert_eq!(claim_keeping(&mut h, 0, 0, 0), Err(PhysAllocError::ZeroFrameCount));
    assert_eq!(h.holds, 0);
    quarantine::clear();
}
