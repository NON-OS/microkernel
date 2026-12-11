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
//! Nothing runs before the owner approves the sealed tests, and an attempt
//! The two rules of agent_graph::rules, checked on every input up to a size:
//! every write path over a three-letter alphabet up to four bytes against
//! every set of up to two sealed paths, and every sealed-test outcome of up
//! to four tests with and without approval. Each is checked against what it
//! promises, stated in the plain terms of task_graph.md.

use agent_graph::rules::{
    bound_green, folder_clear, loop_ended, may_merge, repeats, rewind_allowed, same, under,
    write_allowed,
};

fn paths(max: usize) -> Vec<Vec<u8>> {
    let mut all = vec![Vec::new()];
    let mut last = vec![Vec::new()];
    for _ in 0..max {
        last = last
            .iter()
            .flat_map(|p: &Vec<u8>| b"ab/".iter().map(move |c| [p.as_slice(), &[*c]].concat()))
            .collect();
        all.extend(last.clone());
    }
    all
}

/// `path` names `sealed` or something inside it, by string comparison.
fn touches(path: &[u8], sealed: &[u8]) -> bool {
    path == sealed || path.starts_with(&[sealed, b"/"].concat())
}

#[test]
fn no_write_touching_a_sealed_path_is_ever_allowed() {
    let all = paths(4);
    let sealed_sets: Vec<Vec<Vec<u8>>> = all
        .iter()
        .filter(|s| !s.is_empty() && s.len() <= 3)
        .flat_map(|a| all.iter().filter(|b| b.len() <= 2).map(move |b| vec![a.clone(), b.clone()]))
        .collect();
    let mut checked = 0u64;
    for sealed in &sealed_sets {
        for p in &all {
            let hits = sealed.iter().any(|s| touches(p, s));
            assert_eq!(write_allowed(true, p, sealed), !hits, "{p:?} {sealed:?}");
            assert!(!write_allowed(false, p, sealed));
            checked += 1;
        }
    }
    assert_eq!(checked, 61_347);
}

#[test]
fn under_is_the_folder_rule() {
    let all = paths(4);
    for p in &all {
        for f in &all {
            assert_eq!(under(p, f), touches(p, f), "{p:?} {f:?}");
        }
    }
}

fn bools(n: usize, bits: u32) -> Vec<bool> {
    (0..n).map(|i| bits >> i & 1 == 1).collect()
}

#[test]
fn a_merge_needs_every_bound_sealed_test_green_and_an_approval() {
    for n in 0..=4usize {
        for bits in 0..1u32 << (3 * n) {
            let (proves, before, now) =
                (bools(n, bits), bools(n, bits >> n), bools(n, bits >> (2 * n)));
            let bound_pass = (0..n).all(|s| !(proves[s] || before[s]) || now[s]);
            assert_eq!(bound_green(&proves, &before, &now), bound_pass);
            for approved in [false, true] {
                assert_eq!(may_merge(&proves, &before, &now, approved), approved && bound_pass);
            }
        }
    }
}

#[test]
fn lists_of_different_lengths_merge_nothing() {
    let (t, f) = ([true, true], [false]);
    assert!(!may_merge(&t, &t, &f, true));
    assert!(!may_merge(&t, &f, &t, true));
    assert!(!may_merge(&f, &t, &t, true));
}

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

#[test]
fn no_folder_given_to_a_task_is_holds_or_lies_inside_a_sealed_test() {
    let all = paths(3);
    let mut checked = 0u32;
    for s in all.iter().filter(|s| !s.is_empty()) {
        for t in all.iter().filter(|t| t.len() <= 2) {
            let sealed = vec![s.clone(), t.clone()];
            for f in &all {
                let clash = sealed.iter().any(|s| touches(s, f) || touches(f, s));
                assert_eq!(folder_clear(f, &sealed), !clash, "{f:?} {sealed:?}");
                checked += 1;
            }
        }
    }
    assert!(checked > 10_000, "{checked}");
}
