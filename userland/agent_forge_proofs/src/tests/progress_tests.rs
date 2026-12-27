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

//! A person watching a build is told each step as the run records it: the
//! plan, each attempt, each file written, each test, the review, the merge
//! and the ship, in order; and a build no one watches says nothing.

use std::cell::RefCell;

use crate::project::{config, run, script, BAD, GOOD};

thread_local! {
    static HEARD: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

pub(super) fn hear(line: &str) {
    HEARD.with(|h| h.borrow_mut().push(line.to_string()));
}

pub(super) fn heard() -> Vec<String> {
    HEARD.with(|h| h.borrow().clone())
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn each_step_of_a_build_is_told_in_order() {
    let mut cfg = config(false);
    cfg.say = Some(hear);
    let (outcome, _s) = run(&mut script(&[BAD, GOOD]), &cfg);
    assert!(outcome.unwrap_or_else(|e| panic!("{e}")).shipped);
    let want = [
        "planning the build",
        "task 1: the adding script",
        "task 1, attempt 1: the coder is writing",
        "  wrote src/add.sh",
        "  fail  tests/sealed/test_add.sh",
        "  put back: the tests failed",
        "task 1, attempt 2: the coder is writing",
        "  wrote src/add.sh",
        "  pass  tests/sealed/test_add.sh",
        "  review: approved",
        "  merged: 1 file, +1 -0 lines",
        "shipped: every task merged, every sealed test passes",
    ];
    assert_eq!(heard(), want);
}

#[test]
fn a_task_that_runs_out_says_what_it_spent() {
    let mut cfg = config(false);
    cfg.say = Some(hear);
    let (outcome, _s) = run(&mut script(&[BAD, BAD, BAD]), &cfg);
    assert!(!outcome.unwrap_or_else(|e| panic!("{e}")).shipped);
    let lines = heard();
    assert!(lines.iter().any(|l| l == "  the same failed change again"), "{lines:?}");
    let last = lines.last().map(String::as_str);
    assert!(last.is_some_and(|l| l.starts_with("task 1 ended after attempt ")), "{lines:?}");
    assert!(!lines.iter().any(|l| l.starts_with("shipped")), "{lines:?}");
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn a_build_no_one_watches_says_nothing() {
    let (outcome, _s) = run(&mut script(&[GOOD]), &config(false));
    assert!(outcome.unwrap_or_else(|e| panic!("{e}")).shipped);
    assert_eq!(heard(), Vec::<String>::new());
}
