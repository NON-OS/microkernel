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

//! A tester speaks once for a task: its file is kept and run on every
//! later change the sealed tests pass, so the coder is held to one set of
//! extra tests. A kept file the coder was told of that fails the next such
//! change too is set aside, and the reviewer reads that change alone.

use agent_graph::event::Event;

use super::progress_tests::{hear, heard};
use crate::project::{config, log, run, APPROVE, GOOD, PLAN};
use crate::scratch::Scratch;
use crate::script::Script;

/// Passes the sealed test and, unlike GOOD, adds nothing to one argument.
const LONE: &str = "FILE: src/add.sh\n```\necho $(($1 + ${2:-0}))\n```\n";
/// The sealed test passes on it; it is GOOD written another way.
const SPACED: &str = "FILE: src/add.sh\n```\necho $(( $1 + $2 ))\n```\n";
const ONE_ARGUMENT: &str = "FILE: test_extra.sh\n```\n[ \"$(sh src/add.sh 7)\" = 7 ]\n```\n";
const WRONG_TEST: &str = "FILE: test_extra.sh\n```\n[ \"$(sh src/add.sh 1 1)\" = 3 ]\n```\n";
const REJECT: &str = "It does not do the task.\nVERDICT: REJECT";
const EVIDENCE: &str = "extra tests failed";

fn engine(answers: &[(&str, &str)]) -> Script {
    answers.iter().fold(Script::default().answer("planner", PLAN), |s, (who, a)| s.answer(who, a))
}

fn added(s: &Scratch) -> Vec<(u16, u16)> {
    let tested = |r: &agent_graph::event::Record| match r.event {
        Event::Tested { added_passed, added_failed, .. } => Some((added_passed, added_failed)),
        _ => None,
    };
    log(s.path()).iter().filter_map(tested).collect()
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn a_tester_is_asked_once_and_its_file_is_run_on_the_next_change() {
    let mut e = engine(&[
        ("coder", GOOD),
        ("tester", ONE_ARGUMENT),
        ("reviewer", REJECT),
        ("coder", LONE),
        ("tester", WRONG_TEST),
        ("reviewer", APPROVE),
    ]);
    let (outcome, s) = run(&mut e, &config(true));
    assert!(outcome.unwrap_or_else(|e| panic!("{e}")).shipped);
    assert_eq!(e.shown("tester").len(), 1, "the tester is not asked for a second file");
    assert_eq!(added(&s), [(0, 1), (1, 0)], "the kept file fails GOOD and passes LONE");
    let reviews = e.shown("reviewer");
    assert!(reviews[0].contains(EVIDENCE) && !reviews[1].contains(EVIDENCE));
    assert!(e.shown("coder")[1].contains(EVIDENCE), "the coder is told what failed");
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn a_kept_test_that_fails_the_next_green_change_too_is_set_aside() {
    let mut e = engine(&[
        ("coder", GOOD),
        ("tester", WRONG_TEST),
        ("reviewer", REJECT),
        ("coder", SPACED),
        ("reviewer", APPROVE),
    ]);
    let mut cfg = config(true);
    cfg.say = Some(hear);
    let (outcome, s) = run(&mut e, &cfg);
    assert!(outcome.unwrap_or_else(|e| panic!("{e}")).shipped);
    assert_eq!(e.shown("tester").len(), 1);
    assert_eq!(added(&s), [(0, 1), (0, 1)], "the failure is still counted in the log");
    assert!(heard().iter().any(|l| l.starts_with("  set aside: ")), "the watcher is told");
    let reviews = e.shown("reviewer");
    assert!(reviews[0].contains(EVIDENCE), "the first failure is evidence");
    assert!(!reviews[1].contains(EVIDENCE), "the second is set aside: {}", reviews[1]);
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn a_failure_the_coder_was_never_told_of_is_evidence() {
    let mut e = engine(&[
        ("coder", LONE),
        ("tester", ONE_ARGUMENT),
        ("reviewer", REJECT),
        ("coder", GOOD),
        ("reviewer", APPROVE),
    ]);
    let (outcome, s) = run(&mut e, &config(true));
    assert!(outcome.unwrap_or_else(|e| panic!("{e}")).shipped);
    assert_eq!(added(&s), [(1, 0), (0, 1)]);
    let reviews = e.shown("reviewer");
    assert!(!reviews[0].contains(EVIDENCE));
    assert!(reviews[1].contains(EVIDENCE), "a first failure is shown, whenever it comes");
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn a_file_that_judges_nothing_is_not_kept_and_the_tester_is_asked_again() {
    let cut_off = "FILE: test_extra.sh\n```\nif [ \"$(sh src/add.sh 1 1)\" = 2 ]; then\n```\n";
    let mut e = engine(&[
        ("coder", GOOD),
        ("tester", cut_off),
        ("reviewer", REJECT),
        ("coder", SPACED),
        ("tester", ONE_ARGUMENT),
        ("reviewer", APPROVE),
    ]);
    let (outcome, s) = run(&mut e, &config(true));
    assert!(outcome.unwrap_or_else(|e| panic!("{e}")).shipped);
    assert_eq!(e.shown("tester").len(), 2);
    assert_eq!(added(&s), [(0, 0), (0, 1)]);
    assert!(e.shown("reviewer")[1].contains(EVIDENCE));
}
