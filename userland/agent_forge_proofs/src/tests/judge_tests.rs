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
//! The judges after the coder do their part however a model words it: the
//! the file of tester runs under the name the forge gives it, whatever the model
//! called it, and a review cut short before its verdict is asked for the
//! verdict alone rather than counted as a rejection.

use agent_graph::event::Event;

use crate::project::{config, log, run, APPROVE, GOOD, PLAN};
use crate::scratch::Scratch;
use crate::script::Script;

const ODD_NAME: &str = "FILE: test_extra.adder\n```\n[ \"$(sh src/add.sh 1 1)\" = 2 ]\n```\n";
const NO_VERDICT: &str = "The script reads its two arguments and prints their sum, and the";

fn tested(s: &Scratch) -> Vec<(u16, u16)> {
    log(s.path())
        .iter()
        .filter_map(|r| match r.event {
            Event::Tested { added_passed, added_failed, .. } => Some((added_passed, added_failed)),
            _ => None,
        })
        .collect()
}

#[test]
fn the_testers_file_runs_whatever_the_model_named_it() {
    let mut engine = Script::default()
        .answer("planner", PLAN)
        .answer("coder", GOOD)
        .answer("tester", ODD_NAME)
        .answer("reviewer", APPROVE);
    let (outcome, s) = run(&mut engine, &config(true));
    assert!(outcome.unwrap_or_else(|e| panic!("{e}")).shipped);
    assert_eq!(tested(&s), [(1, 0)]);
    assert!(engine.shown("tester")[0].contains("Name your file test_extra.sh."));
}

#[test]
fn a_review_cut_short_is_asked_for_its_verdict() {
    let mut engine = Script::default()
        .answer("planner", PLAN)
        .answer("coder", GOOD)
        .answer("reviewer", NO_VERDICT)
        .answer("reviewer", "VERDICT: APPROVE");
    let (outcome, s) = run(&mut engine, &config(false));
    assert!(outcome.unwrap_or_else(|e| panic!("{e}")).shipped);
    let asked = engine.shown("reviewer");
    assert_eq!(asked.len(), 2);
    assert!(asked[1].contains(NO_VERDICT) && asked[1].contains("Give your verdict alone now"));
    assert!(log(s.path()).iter().any(|r| matches!(r.event, Event::Merged { .. })));
}

#[test]
fn a_review_that_never_states_a_verdict_is_a_rejection() {
    let mut engine = Script::default()
        .answer("planner", PLAN)
        .answer("coder", GOOD)
        .answer("reviewer", NO_VERDICT);
    let (outcome, s) = run(&mut engine, &config(false));
    assert!(!outcome.unwrap_or_else(|e| panic!("{e}")).shipped);
    assert!(!log(s.path()).iter().any(|r| matches!(r.event, Event::Merged { .. })));
}
