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
use super::wait::{
    decide, late_rest_ms, Decision, LATE_BUDGET_MS, LATE_PAUSE_MS, LATE_REST_MAX_MS,
};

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
}

/// With no disk up at all, a late port is waited on past the budget, the
/// rests growing with the wait up to a minute, so a drive that comes up
/// late is served and one that never does is asked at most once a minute.
#[test]
fn with_no_disk_up_a_late_port_is_waited_on_past_the_budget() {
    assert_eq!(decide(&[], 1, LATE_BUDGET_MS), Decision::Wait);
    assert_eq!(decide(&[], 2, u64::MAX), Decision::Wait);
    assert_eq!(decide(&[], 0, u64::MAX), Decision::Nothing, "none late: nothing to wait for");
    assert_eq!(late_rest_ms(0), LATE_PAUSE_MS);
    assert_eq!(late_rest_ms(LATE_BUDGET_MS - 1), LATE_PAUSE_MS);
    assert_eq!(late_rest_ms(LATE_BUDGET_MS), 1_000);
    assert_eq!(late_rest_ms(LATE_BUDGET_MS + 40_000), 10_000);
    assert_eq!(late_rest_ms(u64::MAX), LATE_REST_MAX_MS);
    let mut spent = LATE_BUDGET_MS;
    let mut asks = 0;
    while spent < LATE_BUDGET_MS + 3_600_000 {
        spent += late_rest_ms(spent);
        asks += 1;
    }
    assert!(asks < 90, "an hour past the budget costs {asks} asks");
}

#[test]
fn the_late_ports_rest_by_the_rule() {
    let late = include_str!("../../../capsule_driver_ahci/src/setup/late.rs");
    let took =
        "let (spent, took) = (asked.saturating_sub(start), uptime_ms().saturating_sub(asked));";
    assert!(late.contains(took), "the wait and the ask timed");
    assert!(late.contains("let rest = late_rest_ms(spent).saturating_sub(took);"));
    assert!(late.contains("let _ = nonos_libc::mk_idle_ms(rest);"));
}
