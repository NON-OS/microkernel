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

//! The reported free (allocator/reported.rs) in its holds: every frame of a
//! freed run zeroed before any bit of it is cleared, at most one unit a hold,
//! and a hold of the quarantine set midway stopping the zeroing and keeping
//! the run. reported_match_tests.rs holds its answers to free_contiguous.

use super::alloc_support::{Host, Map, PAGE};
use super::allocator::{free_reported, take_zeroed, FreeReport, Hold, ZERO_UNIT};
use super::quarantine;
use super::types::AllocatorState;

/// The lock of the reported free, checking after every hold that each frame
/// it made free was zeroed in it or before it, and that a hold zeroes at
/// most one unit.
struct Watch<'m> {
    h: Host<'m>,
    zeroed: Vec<u64>,
    used: Vec<bool>,
}

impl Hold for Watch<'_> {
    fn hold<R>(&mut self, f: impl FnOnce(&mut AllocatorState) -> R) -> R {
        let r = self.h.hold(f);
        let now = take_zeroed();
        assert!(now.len() <= ZERO_UNIT, "one hold zeroed {} frames", now.len());
        self.zeroed.extend(now);
        let after = self.h.m.used();
        for (i, (b, a)) in self.used.iter().zip(&after).enumerate() {
            assert!(!*b || *a || self.zeroed.contains(&Map::addr(i)), "frame {i} freed unzeroed");
        }
        self.used = after;
        r
    }

    fn hold_counted<R>(&mut self, f: impl FnOnce(&mut AllocatorState, &mut usize) -> R) -> R {
        let mut promised = self.h.m.promised;
        let r = self.hold(|s| f(s, &mut promised));
        self.h.m.promised = promised;
        r
    }

    fn between(&mut self, _: u32) {}
}

/// The reported free under a `Watch`, the run held by the quarantine from
/// hold number `hold_at` on (0 for never).
pub(super) fn checked_free(
    m: &mut Map,
    addr: u64,
    n: usize,
    hold_at: usize,
) -> (FreeReport, Vec<u64>) {
    watched_free(m, addr, n, move |k| {
        if k == hold_at {
            quarantine::hold(addr, n as u64 * PAGE);
        }
    })
}

/// The reported free under a `Watch`, `meddle` run before each hold with
/// its number, as another CPU would between two holds.
pub(super) fn watched_free(
    m: &mut Map,
    addr: u64,
    n: usize,
    mut meddle: impl FnMut(usize) + 'static,
) -> (FreeReport, Vec<u64>) {
    let used = m.used();
    let mut h = Host::new(m);
    h.meddle = Box::new(move |k, _| meddle(k));
    let mut w = Watch { h, zeroed: Vec::new(), used };
    let got = free_reported(&mut w, addr, n);
    (got, w.zeroed)
}

#[test]
fn a_hold_set_midway_keeps_the_run_and_stops_the_zeroing() {
    quarantine::clear();
    let mut m = Map::of(&[true; 64]);
    let (got, zeroed) = checked_free(&mut m, Map::addr(0), 64, 4);
    assert_eq!(got, FreeReport::Kept);
    assert_eq!(zeroed, (0..2 * ZERO_UNIT).map(Map::addr).collect::<Vec<_>>());
    assert_eq!(m.used(), vec![true; 64]);
    quarantine::clear();
    let (got, zeroed) = checked_free(&mut m, Map::addr(0), 64, 0);
    assert_eq!((got, zeroed.len(), m.s.free_frames()), (FreeReport::Freed, 64, 64));
}
