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

//! O-K11 over random runs: parks, single and contiguous frees, kept holds
//! and releases in any order never give back a frame a hold meets, make
//! each free at most once, and leave swallowed only what is kept for good.

use super::quarantine::lent::FRAME;
use super::quarantine_lent_tests::{rec, Rig, State, FRAMES};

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
        for f in rec(&r.held) {
            assert!(r.held.meets(f.start, f.frames * FRAME), "{f:?} swallowed with no hold left");
        }
        let recorded: u64 = rec(&r.held).iter().map(|f| f.frames).sum();
        let swallowed = r.frames.values().filter(|&&s| s == State::Swallowed).count() as u64;
        assert_eq!(recorded, swallowed, "every swallowed frame is in one record");
    }
}

