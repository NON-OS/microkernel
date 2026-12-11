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
//! The loop guard and the rewind of agent_graph::rules, on every input up to
//! a size: every list of up to three failed attempts over three bases and
//! three diffs against every base and diff, every repeat count, and a rewind
//! to every base it might name.

use agent_graph::rules::{loop_ended, repeats, rewind_allowed, same};

fn hash(b: u8) -> [u8; 32] {
    let mut h = [0u8; 32];
    h[31] = b;
    h[0] = b / 2;
    h
}

#[test]
fn a_repeat_is_the_same_change_from_the_same_base_and_the_guard_ends_the_second() {
    // Every list of up to three failed attempts over three bases and three
    // diffs, against every base and diff.
    let pairs: Vec<(u8, u8)> = (0..3).flat_map(|b| (0..3).map(move |d| (b, d))).collect();
    let mut lists: Vec<Vec<(u8, u8)>> = vec![Vec::new()];
    for _ in 0..3 {
        let longer: Vec<Vec<(u8, u8)>> = lists
            .iter()
            .filter(|l| l.len() == lists.iter().map(Vec::len).max().unwrap_or(0))
            .flat_map(|l| pairs.iter().map(move |p| [l.as_slice(), &[*p]].concat()))
            .collect();
        lists.extend(longer);
    }
    let mut checked = 0u32;
    for l in &lists {
        let bases: Vec<[u8; 32]> = l.iter().map(|(b, _)| hash(*b)).collect();
        let diffs: Vec<[u8; 32]> = l.iter().map(|(_, d)| hash(*d)).collect();
        for (b, d) in &pairs {
            assert_eq!(repeats(&bases, &diffs, &hash(*b), &hash(*d)), l.contains(&(*b, *d)));
            checked += 1;
        }
    }
    assert_eq!(checked, 9 * (1 + 9 + 81 + 729));
    for r in 0..=u8::MAX {
        assert_eq!(loop_ended(r), r >= 2);
    }
}

#[test]
fn a_rewind_puts_back_exactly_the_base_for_a_shown_cause() {
    for (a, b) in [(0u8, 0u8), (0, 1), (5, 5), (5, 4)] {
        for shown in [false, true] {
            assert_eq!(rewind_allowed(&hash(a), &hash(b), shown), shown && a == b);
        }
    }
    let mut h = hash(7);
    for i in 0..32 {
        h[i] ^= 1;
        assert!(!same(&hash(7), &h), "byte {i}");
        h[i] ^= 1;
    }
}
