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

//! Condition 2 of the first review and condition 6 (N6) of the second:
//! with ordinary allocations and frees interleaved, no stage claim and no
//! promise is admitted unless the reserve stays free beyond every promise
//! outstanding at that moment, no sum wraps, and a promise never takes
//! more than it holds. Every sequence of up to five steps over small
//! counts is run, the reserve scaled down to 2.

use super::promise_rule::{admits, after_give_back, after_take};

const KEEP: usize = 2;

#[derive(Clone, Copy, Debug)]
enum Step {
    Claim(usize),
    Promise(usize),
    Take,
    GiveBack,
    Ordinary,
    Free(usize),
}

#[derive(Clone, Copy, Debug, Default)]
struct Machine {
    free: usize,
    promised: usize,
    // Frames the one open promise of the model holds and has not taken.
    holds: usize,
}

/// One step; true when a claim or a promise was admitted.
fn run(m: &mut Machine, step: Step) -> bool {
    match step {
        Step::Claim(n) | Step::Promise(n) if admits(m.free, m.promised, n, KEEP) => {
            if let Step::Claim(_) = step {
                m.free -= n;
            } else {
                m.promised += n;
                m.holds += n;
            }
            true
        }
        Step::Take if m.holds > 0 && m.free > 0 => {
            m.free -= 1;
            m.promised = after_take(m.promised).expect("a frame of the open promise");
            m.holds -= 1;
            false
        }
        Step::GiveBack => {
            m.promised = after_give_back(m.promised, m.holds).expect("what it holds");
            m.holds = 0;
            false
        }
        Step::Ordinary if m.free > 0 => {
            m.free -= 1;
            false
        }
        Step::Free(n) => {
            m.free += n;
            false
        }
        _ => false,
    }
}

fn steps() -> Vec<Step> {
    let mut all = vec![Step::Take, Step::GiveBack, Step::Ordinary];
    all.extend((0..=4).flat_map(|n| [Step::Claim(n), Step::Promise(n), Step::Free(n)]));
    all
}

fn walk(m: Machine, depth: usize, all: &[Step]) {
    assert!(m.holds <= m.promised, "a promise holds more than is promised: {m:?}");
    if depth == 0 {
        return;
    }
    for &step in all {
        let mut next = m;
        if run(&mut next, step) {
            assert!(next.free >= next.promised + KEEP, "{m:?} then {step:?}: reserve broken");
        }
        walk(next, depth - 1, all);
    }
}

#[test]
fn no_interleaving_admits_a_claim_or_promise_into_the_reserve() {
    let all = steps();
    for free in 0..=8 {
        walk(Machine { free, ..Machine::default() }, 5, &all);
    }
}

#[test]
fn the_sums_refuse_on_overflow_and_never_subtract() {
    let max = usize::MAX;
    assert!(!admits(max, 1, max, 0) && !admits(max, max, 1, 0) && !admits(max, 0, 1, max));
    assert!(admits(max, 0, max, 0) && admits(max, max - 2, 1, 1));
    // Ordinary allocations took free below what is promised: nothing more
    // is admitted, rather than a wrapped difference admitting everything.
    assert!(!admits(3, 10, 0, 0) && !admits(3, 10, 1, 2));
    assert_eq!(after_give_back(3, 10), None, "a broken count, never wrapped");
    assert_eq!(after_take(0), None);
}
