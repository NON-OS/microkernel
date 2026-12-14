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
//! The search for the width of the crew: it tries every width a crew of
//! its size has, holds the one with the fewest ticks a round, the widest
//! of equals, and searches again after the hold.

use tide_engine::pool::{Tune, HOLD, SEARCH};

/// Runs one search over `hands`, each round taking `ticks(width)`; the
/// widths it tried.
fn search(t: &mut Tune, hands: u32, ticks: impl Fn(u32) -> u64) -> Vec<u32> {
    let mut tried = Vec::new();
    for _ in 0..SEARCH {
        let w = t.width(hands);
        if !tried.contains(&w) {
            tried.push(w);
        }
        assert!(!t.took(ticks(w)), "no new search within a search");
    }
    tried.sort_unstable();
    tried
}

#[test]
fn a_search_tries_every_halving_of_the_threads() {
    let cases: [(u32, &[u32]); 5] =
        [(7, &[0, 1, 3, 7]), (6, &[0, 2, 6]), (15, &[0, 1, 3, 7, 15]), (1, &[0, 1]), (0, &[0])];
    // Past sixteen threads, the five widest.
    assert_eq!(search(&mut Tune::new(), 31, |_| 1), [1, 3, 7, 15, 31]);
    for (hands, want) in cases {
        assert_eq!(search(&mut Tune::new(), hands, |_| 1), want, "{hands} hands");
    }
}

#[test]
fn the_fastest_width_is_held_then_searched_for_again() {
    let mut t = Tune::new();
    // A guest where every worker woken costs more than it does.
    search(&mut t, 7, |w| 100 + 50 * u64::from(w));
    assert!(!t.searching());
    for _ in 0..HOLD - 1 {
        assert_eq!(t.width(7), 0);
        assert!(!t.took(100));
    }
    assert_eq!(t.width(7), 0);
    assert!(t.took(100), "the hold ends in a new search");
    assert!(t.searching());
    // A machine where each worker shares the work.
    search(&mut t, 7, |w| 800 / (u64::from(w) + 1));
    assert_eq!(t.width(7), 7);
}

#[test]
fn equal_widths_hold_the_widest() {
    let mut t = Tune::new();
    search(&mut t, 3, |_| 40);
    assert_eq!(t.width(3), 3);
    let mut t = Tune::new();
    search(&mut t, 3, |w| if w == 0 { 90 } else { 40 });
    assert_eq!(t.width(3), 3, "widths 1 and 3 tie; the wider is held");
}
