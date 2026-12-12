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

//! Where the claim (allocator/keeping.rs, keeping_claim.rs) goes on when
//! its candidate is no longer free: below the highest frame of it taken or
//! held, so a run that overlaps the candidate under that frame is still
//! found; a run past `RUN_MAX` is refused before any hold; and every hold
//! that does not end the search lets the lock go.

use super::alloc_support::{Host, Map, PAGE};
use super::allocator::{claim_keeping, RUN_MAX};
use super::quarantine;
use crate::memory::phys::error::PhysAllocError;

/// Frames 0 and 1 in use, 2 to 11 free: a claim of 4 finds 8 first.
fn map() -> Map {
    Map::of(&(0..12).map(|i| i < 2).collect::<Vec<_>>())
}

#[test]
fn a_frame_taken_at_the_top_of_the_candidate_moves_the_search_only_below_it() {
    quarantine::clear();
    let mut m = map();
    let mut h = Host::new(&mut m);
    h.meddle = Box::new(|n, m: &mut Map| {
        if n == 2 {
            m.set(11);
        }
    });
    assert_eq!(claim_keeping(&mut h, 4, 0, 0), Ok(Map::addr(7)));
    assert_eq!((h.holds, h.betweens.clone()), (4, vec![1, 2, 3]));
    drop(h);
    assert_eq!(m.s.free_frames(), m.recount());
}

#[test]
fn a_hold_at_the_top_of_the_candidate_moves_the_search_only_below_it() {
    quarantine::clear();
    let mut m = map();
    quarantine::hold_lent(Map::addr(11), PAGE);
    assert_eq!(claim_keeping(&mut Host::new(&mut m), 4, 0, 0), Ok(Map::addr(7)));
    quarantine::clear();
    quarantine::hold_lent(Map::addr(2), PAGE);
    quarantine::hold_lent(Map::addr(9), 2 * PAGE);
    let top = quarantine::held_top(Map::addr(0), 12 * PAGE);
    assert_eq!(top, Some(Map::addr(11) - 1), "the last byte of the highest hold met");
    quarantine::clear();
    let mut m = map();
    quarantine::hold_lent(Map::addr(9), 2 * PAGE);
    assert_eq!(claim_keeping(&mut Host::new(&mut m), 4, 0, 0), Ok(Map::addr(5)));
    quarantine::clear();
}

#[test]
fn a_run_past_run_max_is_refused_before_any_hold() {
    let mut m = Map::new(16);
    let mut h = Host::new(&mut m);
    let got = claim_keeping(&mut h, RUN_MAX + 1, 0, 0);
    assert_eq!((got, h.holds), (Err(PhysAllocError::RunTooLong), 0));
}
