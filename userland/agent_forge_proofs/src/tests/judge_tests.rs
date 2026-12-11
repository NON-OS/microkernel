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
//! verdict alone rather than counted as a rejection. A tester failing test
//! never turns a change red whose sealed tests passed: the reviewer weighs it,
//! and the coder hears of it only if the reviewer rejects.

use agent_graph::event::Event;

use crate::project::{config, log, run, APPROVE, BAD, GOOD, PLAN};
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

/// A tester test the right code fails.
const WRONG_TEST: &str = "FILE: test_extra.sh\n```\n[ \"$(sh src/add.sh 1 1)\" = 3 ]\n```\n";

#[test]
fn a_testers_wrong_test_is_evidence_for_the_reviewer_not_a_veto() {
    let mut engine = Script::default()
        .answer("planner", PLAN)
        .answer("coder", GOOD)
        .answer("tester", WRONG_TEST)
        .answer("reviewer", APPROVE);
    let (outcome, s) = run(&mut engine, &config(true));
    assert!(outcome.unwrap_or_else(|e| panic!("{e}")).shipped);
    assert_eq!(tested(&s), [(0, 1)]);
    assert!(engine.shown("reviewer")[0].contains("A tester's extra tests failed"));
}

#[test]
fn the_coder_hears_of_the_testers_failure_only_when_the_reviewer_rejects() {
    let mut engine = Script::default()
        .answer("planner", PLAN)
        .answer("coder", GOOD)
        .answer("tester", WRONG_TEST)
        .answer("reviewer", "It is wrong.\nVERDICT: REJECT");
    let (outcome, _s) = run(&mut engine, &config(true));
    outcome.unwrap_or_else(|e| panic!("{e}"));
    let coder = engine.shown("coder");
    assert!(!coder[0].contains("tester's extra tests failed"));
    assert!(
        coder[1].contains("The reviewer rejected it")
            && coder[1].contains("A tester's extra tests failed")
    );
}

#[test]
fn how_often_testers_fail_green_code_is_counted_from_the_logs() {
    let mut engine = Script::default()
        .answer("planner", PLAN)
        .answer("coder", GOOD)
        .answer("tester", WRONG_TEST)
        .answer("reviewer", APPROVE);
    let (outcome, s) = run(&mut engine, &config(true));
    outcome.unwrap_or_else(|e| panic!("{e}"));
    let report = agent_forge::cli::testers(s.path()).unwrap_or_else(|e| panic!("{e}"));
    assert!(
        report.contains("run 1\n")
            && report.contains("failed 1\n")
            && report.ends_with("share 100.0%\n"),
        "{report}"
    );
}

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
fn a_testers_file_that_does_not_parse_is_no_evidence() {
    let cut_off = "FILE: test_extra.sh\n```\nif [ \"$(sh src/add.sh 1 1)\" = 2 ]; then\n```\n";
    let mut engine = Script::default()
        .answer("planner", PLAN)
        .answer("coder", GOOD)
        .answer("tester", cut_off)
        .answer("reviewer", APPROVE);
    let (outcome, s) = run(&mut engine, &config(true));
    assert!(outcome.unwrap_or_else(|e| panic!("{e}")).shipped);
    assert_eq!(tested(&s), [(0, 0)]);
    assert!(!engine.shown("reviewer")[0].contains("A tester's extra tests failed"));
}

#[test]
fn a_tester_test_that_never_reaches_the_code_is_not_held_against_it() {
    use agent_forge::check::unreached;
    assert!(unreached("E       NameError: name 'slugify' is not defined"));
    assert!(unreached("E   ModuleNotFoundError: No module named 'slugs'"));
    assert!(unreached("ERROR collecting added/test_extra.py"));
    assert!(!unreached("E       AssertionError: assert 'a-b' == 'ab'"));
    assert!(!unreached("FAIL - hello world\n  expected: [3]\n  actual:   []"));
}
