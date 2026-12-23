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

//! The way out in order, whole: the disks flushed, the CPUs stopped, the
//! keys and everything after them wiped, then the hand-off; and one line at
//! each point a silent machine could have stopped at.

use super::last_words::Wiped;
use super::machine::{run, Rig};

const HALTED: &str = "[ZS] every other cpu has halted: wiping memory";
const NOT_HALTED: &str = "[ZS] a cpu did not halt: wiping what this one can";
const WIPED: &str = "[ZS] the wipe has finished";
const HANDING_OVER: &str = "[ZS] handing the machine to the firmware";

const BEFORE: [&str; 6] = ["flush", "read way", "mask", "stop begins", "stop", "halted?"];
const PARTS: [&str; 12] = [
    "devices",
    "volume key",
    "key vault",
    "dma",
    "frame",
    "spaces",
    "ranges",
    "stacks",
    "names",
    "log",
    "tail",
    "heap",
];

fn whole(stop: &[&str]) -> Vec<String> {
    let after = [WIPED, HANDING_OVER, "S5"];
    let all = BEFORE.iter().chain(stop).chain(&PARTS).chain(&after);
    all.map(|s| s.to_string()).collect()
}

#[test]
fn flush_then_stop_then_keys_then_the_rest_then_s5() {
    let out = run(Rig::default());
    assert_eq!(out.steps, whole(&["alone", HALTED]));
    assert_eq!(out.wiped, Wiped::Whole);
}

#[test]
fn a_cpu_that_misses_the_stop_is_halted_by_nmi_and_nothing_is_skipped() {
    let out = run(Rig { halts_after: 1, fails: None });
    assert_eq!(out.steps, whole(&["nmi", "halted?", "alone", HALTED]));
    assert_eq!(out.wiped, Wiped::Whole);
}

#[test]
fn a_cpu_that_never_halts_leaves_no_lock_taken_over_and_still_ends_in_s5() {
    let out = run(Rig { halts_after: 9, fails: None });
    let has = |step: &str| out.steps.iter().any(|s| s == step);
    assert!(!has("alone"), "a lock taken over from a CPU that runs");
    assert!(!has("ranges") && !has("stacks") && !has("spaces") && has("spaces, tried"));
    assert!(has(NOT_HALTED) && !has(HALTED));
    assert_eq!(out.steps.iter().filter(|s| *s == "halted?").count(), 2, "asked without end");
    assert_eq!(out.wiped, Wiped::Partly);
    assert_eq!(out.steps[out.steps.len() - 3..], [WIPED, HANDING_OVER, "S5"]);
}
