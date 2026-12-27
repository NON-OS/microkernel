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
//! With two drives, the choice waits inside a stated budget for a port that
//! held something but had not come up, and serves the disk that carries NONOS
//! over a blank one that answered first.

use super::candidate::Candidate;
use super::wait::{decide, Decision, LATE_BUDGET_MS};

const BLANK: Candidate = Candidate { controller: 0, port: 0, store: false, plan: false };
const NONOS: Candidate = Candidate { controller: 1, port: 2, store: true, plan: false };

#[test]
fn a_disk_carrying_nonos_is_served_at_once() {
    match decide(&[BLANK, NONOS], 1, 0) {
        Decision::Serve(c) => assert!(c.index == 1 && !c.fallback),
        d => panic!("{d:?}"),
    }
}

#[test]
fn a_blank_disk_waits_while_a_port_is_late_and_the_budget_lasts() {
    assert_eq!(decide(&[BLANK], 1, 0), Decision::Wait);
    assert_eq!(decide(&[BLANK], 2, LATE_BUDGET_MS - 1), Decision::Wait);
    assert_eq!(decide(&[], 1, 0), Decision::Wait, "nothing up yet, one late");
}

#[test]
fn the_late_nonos_disk_that_comes_up_is_the_one_served() {
    assert_eq!(decide(&[BLANK], 1, 4_000), Decision::Wait);
    match decide(&[BLANK, NONOS], 0, 9_000) {
        Decision::Serve(c) => assert!(c.index == 1 && !c.fallback),
        d => panic!("{d:?}"),
    }
}

#[test]
fn past_the_budget_or_with_none_late_the_first_disk_is_served() {
    for (late, spent) in [(0, 0), (1, LATE_BUDGET_MS), (3, u64::MAX)] {
        match decide(&[BLANK], late, spent) {
            Decision::Serve(c) => assert!(c.index == 0 && c.fallback),
            d => panic!("{late} {spent}: {d:?}"),
        }
    }
    assert_eq!(decide(&[], 0, 0), Decision::Nothing);
    assert_eq!(decide(&[], 1, LATE_BUDGET_MS), Decision::Nothing);
}
