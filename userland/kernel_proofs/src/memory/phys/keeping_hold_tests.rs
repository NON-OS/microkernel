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

//! The claim in holds (allocator/keeping.rs): a frame taken between the search
//! and the claim, or a hold of the quarantine over the candidate, moves the
//! search on below it, at most `RETRIES` times; a search over a large map
//! reads `SCAN_WORDS` words a hold and lets the lock go between holds.

use super::alloc_support::{Host, Map, PAGE};
use super::allocator::{claim_keeping, RETRIES, SCAN_WORDS};
use super::quarantine;
use crate::memory::phys::error::PhysAllocError;

/// Free runs of 4 frames at 4, 12, 20, ... under used frames between them.
fn runs(len: usize) -> Map {
    Map::of(&(0..len).map(|i| i % 8 < 4).collect::<Vec<_>>())
}

#[test]
fn a_frame_taken_before_the_claim_moves_the_search_below_it() {
    let mut m = runs(64);
    let mut h = Host::new(&mut m);
    h.meddle = Box::new(|n, m: &mut Map| {
        if n == 2 {
            m.set(61);
        }
    });
    let got = claim_keeping(&mut h, 4, 0, 0);
    assert_eq!(got, Ok(Map::addr(52)));
    assert_eq!(h.holds, 4);
    drop(h);
    assert_eq!(m.s.free_frames(), m.recount());
}

#[test]
fn a_run_the_quarantine_holds_is_never_claimed() {
    quarantine::clear();
    let mut m = runs(64);
    quarantine::hold(Map::addr(62), PAGE);
    let got = claim_keeping(&mut Host::new(&mut m), 4, 0, 0);
    assert_eq!(got, Ok(Map::addr(52)));
    assert!((60..64).all(|i| !m.used()[i]));
    quarantine::clear();
}

#[test]
fn the_search_moves_on_retries_times_then_answers_enomem() {
    let mut m = runs(128);
    let before = m.used();
    let mut h = Host::new(&mut m);
    // Before every claim hold, take the top frame of the highest free run of 4.
    h.meddle = Box::new(|n, m: &mut Map| {
        let u = m.used();
        if let Some(i) = (0..u.len() - 3).rev().find(|&i| u[i..i + 4].iter().all(|&x| !x)) {
            if n % 2 == 0 {
                m.set(i + 3);
            }
        }
    });
    let got = claim_keeping(&mut h, 4, 0, 0);
    assert_eq!(got, Err(PhysAllocError::OutOfMemory));
    assert_eq!(h.holds, 2 * (RETRIES as usize + 1));
    drop(h);
    let after = m.used();
    let taken = before.iter().zip(&after).filter(|(b, a)| b != a).count();
    assert_eq!(taken, RETRIES as usize + 1, "only the frames meddled with changed");
}

#[test]
fn a_large_search_takes_one_hold_per_stretch_and_lets_the_lock_go_between() {
    let len = 3 * SCAN_WORDS * 64 + 100;
    let mut used = vec![true; len];
    used[..8].iter_mut().for_each(|u| *u = false);
    let mut m = Map::of(&used);
    let mut h = Host::new(&mut m);
    assert_eq!(claim_keeping(&mut h, 8, 0, 0), Ok(Map::addr(0)));
    let stretches = len.div_ceil(64).div_ceil(SCAN_WORDS);
    assert_eq!(h.holds, stretches + 1);
    assert_eq!(h.betweens, (1..=stretches as u32).collect::<Vec<_>>());
    let mut none = Map::of(&(0..len).map(|i| i >= 32 || i % 2 == 0).collect::<Vec<_>>());
    let mut h = Host::new(&mut none);
    assert_eq!(claim_keeping(&mut h, 2, 0, 0), Err(PhysAllocError::OutOfMemory));
    assert_eq!(h.holds, stretches);
}

#[test]
fn a_reserve_broken_meanwhile_is_refused_in_the_claim_hold() {
    let mut m = Map::new(64);
    let mut h = Host::new(&mut m);
    h.meddle = Box::new(|n, m: &mut Map| {
        if n == 2 {
            (0..40).for_each(|i| m.set(i));
        }
    });
    assert_eq!(claim_keeping(&mut h, 20, 10, 0), Err(PhysAllocError::OutOfMemory));
    drop(h);
    assert_eq!(m.s.free_frames(), 24);
}
