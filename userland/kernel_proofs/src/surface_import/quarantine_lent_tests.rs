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

//! O-K11: the frames of a parked lend return to the allocator once its hold is
//! released, never while any hold still meets them, each free made once
//! and as it was asked. Driven against a model of frame ownership over
//! random parks, frees, kept holds and releases.

extern crate std;

use std::collections::BTreeMap;
use std::vec::Vec;

use super::quarantine::lent::{Held, Swallowed, FRAME};

const FRAMES: u64 = 64;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum State {
    Owned,
    /// The owner freed it and the quarantine swallowed the free.
    Swallowed,
    Free,
}

struct Rig {
    held: Held,
    frames: BTreeMap<u64, State>,
    lends: Vec<(u64, u64)>,
}

impl Rig {
    fn new() -> Self {
        let frames = (0..FRAMES).map(|f| (f * FRAME, State::Owned)).collect();
        Rig { held: Held::default(), frames, lends: Vec::new() }
    }

    fn owner_frees(&mut self, start: u64, n: u64, run: bool) {
        let all_owned = (0..n).all(|k| self.frames[&(start + k * FRAME)] == State::Owned);
        if !all_owned {
            return;
        }
        let f = Swallowed { start, frames: n, run, zero: !run };
        let to = if self.held.swallow(f) { State::Swallowed } else { State::Free };
        for k in 0..n {
            self.frames.insert(start + k * FRAME, to);
        }
    }

    fn release(&mut self, at: usize) {
        let (start, len) = self.lends.remove(at);
        for f in self.held.release(start, len) {
            assert!(!self.held.meets(f.start, f.frames * FRAME), "given back while held");
            for k in 0..f.frames {
                let s = self.frames.insert(f.start + k * FRAME, State::Free);
                assert_eq!(s, Some(State::Swallowed), "a free made twice, or never asked");
            }
        }
    }
}

#[test]
fn a_frame_freed_under_a_lend_returns_once_its_hold_is_released() {
    let mut r = Rig::new();
    r.held.lent.push((0, 2 * FRAME));
    r.lends.push((0, 2 * FRAME));
    r.owner_frees(0, 1, false);
    r.owner_frees(FRAME, 1, false);
    r.owner_frees(4 * FRAME, 1, false);
    assert_eq!(r.frames[&0], State::Swallowed);
    assert_eq!(r.frames[&(4 * FRAME)], State::Free, "an unheld free goes ahead");
    r.release(0);
    assert_eq!((r.frames[&0], r.frames[&FRAME]), (State::Free, State::Free));
    assert!(r.held.swallowed.is_empty());
}

#[test]
fn a_kept_hold_outlasts_the_lend_and_a_second_lend_outlasts_the_first() {
    let mut r = Rig::new();
    r.held.lent.extend([(0, FRAME), (0, FRAME), (8 * FRAME, FRAME)]);
    r.lends.extend([(0, FRAME), (0, FRAME), (8 * FRAME, FRAME)]);
    r.held.kept.push((8 * FRAME, FRAME));
    r.owner_frees(0, 1, false);
    r.owner_frees(8 * FRAME, 1, false);
    r.release(0);
    assert_eq!(r.frames[&0], State::Swallowed, "the same run lent twice is still held");
    r.release(0);
    assert_eq!(r.frames[&0], State::Free);
    r.release(0);
    assert_eq!(r.frames[&(8 * FRAME)], State::Swallowed, "kept for good");
}

#[test]
fn random_parks_frees_and_releases_never_free_a_held_frame() {
    let mut seed = 0x2545_F491_4F6C_DD1Du64;
    let mut next = |m: u64| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed % m
    };
    for _ in 0..300 {
        let mut r = Rig::new();
        for _ in 0..200 {
            let (start, n) = (next(FRAMES - 4) * FRAME, 1 + next(4));
            match next(10) {
                0..=2 => {
                    r.held.lent.push((start, n * FRAME));
                    r.lends.push((start, n * FRAME));
                }
                3 => r.held.kept.push((start, FRAME)),
                4..=6 => r.owner_frees(start, n, next(2) == 0),
                _ if !r.lends.is_empty() => r.release(next(r.lends.len() as u64) as usize),
                _ => {}
            }
        }
        while !r.lends.is_empty() {
            r.release(0);
        }
        // What is still swallowed is held for good, whole runs at a time.
        assert!(r.held.lent.is_empty());
        for f in &r.held.swallowed {
            assert!(r.held.meets(f.start, f.frames * FRAME), "{f:?} swallowed with no hold left");
        }
        let recorded: u64 = r.held.swallowed.iter().map(|f| f.frames).sum();
        let swallowed = r.frames.values().filter(|&&s| s == State::Swallowed).count() as u64;
        assert_eq!(recorded, swallowed, "every swallowed frame is in one record");
    }
}
