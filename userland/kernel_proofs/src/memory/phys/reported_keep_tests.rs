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

//! A run the reported free (allocator/reported.rs) leaves to the quarantine:
//! no frame of it freed unzeroed, however the holds come and go between two
//! holds of the lock, and its free recorded so the release of the hold
//! zeroes the whole run before it is freed (quarantine.rs, release_lent).

use super::alloc_support::{Host, Map, PAGE};
use super::allocator::{free_reported, free_run, FreeReport, RUN_MAX, ZERO_UNIT};
use super::quarantine::{self, Swallowed};
use super::reported_tests::watched_free;
use crate::memory::phys::error::PhysAllocError;

const N: usize = 64;

fn run(zero: bool) -> Vec<Swallowed> {
    vec![Swallowed { start: Map::addr(0), frames: N as u64, run: true, zero }]
}

/// The record the release of the lend on the run hands back, then the free
/// it makes of a zeroed run: every frame zeroed and freed.
fn released_then_made(m: &mut Map, zero: bool) {
    assert_eq!(quarantine::release_lent(Map::addr(0), N as u64 * PAGE), run(zero));
    let (got, zeroed) = watched_free(m, Map::addr(0), N, |_| {});
    assert_eq!((got, zeroed.len(), m.s.free_frames()), (FreeReport::Freed, N, N));
}

#[test]
fn a_hold_set_and_lifted_between_two_holds_frees_no_frame_unzeroed() {
    quarantine::clear();
    let mut m = Map::of(&[true; N]);
    let len = N as u64 * PAGE;
    let (got, zeroed) = watched_free(&mut m, Map::addr(0), N, move |k| match k {
        4 => quarantine::hold_lent(Map::addr(0), len),
        5 => quarantine::clear(),
        _ => {}
    });
    assert_eq!((got, zeroed.len()), (FreeReport::Kept, 2 * ZERO_UNIT));
    assert_eq!(m.used(), vec![true; N]);
    released_then_made(&mut m, true);
}

#[test]
fn a_hold_set_before_the_last_hold_keeps_the_run_for_zeroing() {
    quarantine::clear();
    let mut m = Map::of(&[true; N]);
    let last = 2 + N / ZERO_UNIT;
    let len = N as u64 * PAGE;
    let (got, zeroed) = watched_free(&mut m, Map::addr(0), N, move |k| {
        if k == last {
            quarantine::hold_lent(Map::addr(0), len);
        }
    });
    assert_eq!((got, zeroed.len()), (FreeReport::Kept, N));
    assert_eq!(m.used(), vec![true; N]);
    released_then_made(&mut m, true);
}

#[test]
fn a_held_run_is_kept_unwritten_and_free_contiguous_records_it_as_before() {
    quarantine::clear();
    let mut m = Map::of(&[true; N]);
    quarantine::hold_lent(Map::addr(0), N as u64 * PAGE);
    let (got, zeroed) = watched_free(&mut m, Map::addr(0), N, |_| {});
    assert_eq!((got, zeroed.len()), (FreeReport::Kept, 0));
    released_then_made(&mut m, true);
    let mut m = Map::of(&[true; N]);
    quarantine::hold_lent(Map::addr(0), N as u64 * PAGE);
    assert_eq!(free_run(&mut m.s, Map::addr(0), N, false), FreeReport::Kept);
    assert_eq!(quarantine::release_lent(Map::addr(0), N as u64 * PAGE), run(false));
}

#[test]
fn a_run_longer_than_run_max_is_refused_before_any_frame_is_zeroed() {
    quarantine::clear();
    super::allocator::take_zeroed();
    let mut m = Map::of(&vec![true; RUN_MAX + 1]);
    let mut h = Host::new(&mut m);
    let got = free_reported(&mut h, Map::addr(0), RUN_MAX + 1);
    assert_eq!((got, h.holds), (FreeReport::Refused(PhysAllocError::RunTooLong), 1));
    assert!(super::allocator::take_zeroed().is_empty());
    drop(h);
    assert_eq!(m.s.free_frames(), 0);
}

/// A run past RUN_MAX is refused on its length alone, before the hold reads
/// the map: its last frame free still answers RunTooLong, never the
/// DoubleFree that only a read of the whole run could find.
#[test]
fn a_run_longer_than_run_max_is_refused_before_the_map_is_read() {
    quarantine::clear();
    let mut used = vec![true; RUN_MAX * 4];
    used[RUN_MAX * 4 - 1] = false;
    let mut m = Map::of(&used);
    let mut h = Host::new(&mut m);
    let got = free_reported(&mut h, Map::addr(0), RUN_MAX * 4);
    assert_eq!(got, FreeReport::Refused(PhysAllocError::RunTooLong));
}
