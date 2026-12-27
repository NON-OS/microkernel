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
//! A reviewer cut short before its verdict is asked for the verdict alone
//! rather than counted as a rejection, one that never states one rejects, and
//! with the sealed tests as the only judge no model reviews at all.

use agent_graph::event::Event;

use crate::project::{config, log, run, BAD, GOOD, PLAN};
use crate::script::Script;

const NO_VERDICT: &str = "The script reads its two arguments and prints their sum, and the";

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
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

/// A tester test the right code fails.
#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn with_the_sealed_tests_as_the_only_judge_no_model_reviews() {
    let mut cfg = config(false);
    cfg.models[3] = agent_forge::forge::SEALED_JUDGE.into();
    let mut engine =
        Script::default().answer("planner", PLAN).answer("coder", BAD).answer("coder", GOOD);
    let (outcome, s) = run(&mut engine, &cfg);
    assert!(outcome.unwrap_or_else(|e| panic!("{e}")).shipped);
    assert!(engine.asked.iter().all(|(m, _)| m != "sealed" && m != "reviewer"));
    let merged: Vec<u16> = log(s.path())
        .iter()
        .filter(|r| matches!(r.event, Event::Merged { .. }))
        .map(|r| r.attempt)
        .collect();
    assert_eq!(merged, [2]);
}

#[test]
fn a_reviewer_has_room_for_its_reason_and_its_verdict() {
    // bench8 and bench9: 3 of 13 first reviews at 160 tokens were cut before
    // their verdict, and the verdict asked for alone then went against the
    // the reasons of the review (bench9 01-roman-numerals).
    let cfg = agent_forge::forge::Config::new(["p", "c", "t", "r"].map(String::from));
    assert!(cfg.answer_tokens[agent_graph::Role::Reviewer as usize] >= 400);
}
