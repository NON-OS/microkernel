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

//! A failed shell check is told with the lines of the sealed test that
//! make it, and nothing is added for a report that names no check or a
//! test that is not a shell script.

use agent_forge::forge::focus;

use crate::project::{config, run, script, GOOD};

const TEST: &str = "#!/bin/sh\nfails=0\ncheck() { [ \"$2\" = \"$3\" ] || echo \"FAIL - $1\"; }\n\n\
out=$(printf 'ab\\nabcd\\n' | sh src/longest.sh); st=$?\n\
check \"longest of two\" \"abcd\" \"$out\"\n\
check \"exit status 0\" \"0\" \"$st\"\n\n\
out=$(printf \"\" | sh src/longest.sh; echo \"status=$?\")\n\
check \"empty input empty output, exit 0\" \"status=0\" \"$out\"\n\n\
bad_case 'a word is invalid' \"two\"\n";
const HEAD: &str = "\nThe checks that failed, as the sealed test makes them:\n";

fn sealed(path: &str) -> Vec<(String, String)> {
    vec![(path.to_string(), TEST.to_string())]
}

#[test]
fn a_failed_check_is_shown_with_the_lines_that_make_it() {
    let report = "FAILED tests/sealed/test_longest.sh\nok - longest of two\n\
                  FAIL - empty input empty output, exit 0\n  expected: [status=0]\n";
    let told = focus(&sealed("tests/sealed/test_longest.sh"), report);
    let block = "out=$(printf \"\" | sh src/longest.sh; echo \"status=$?\")\n\
                 check \"empty input empty output, exit 0\" \"status=0\" \"$out\"\n";
    assert_eq!(told, format!("{HEAD}{block}"));
}

#[test]
fn the_lines_above_stop_at_a_blank_line_and_a_name_may_have_more_after_it() {
    let report = "FAIL - exit status 0\nFAIL - a word is invalid (status=0 stdout=[3])\n";
    let told = focus(&sealed("tests/sealed/test_longest.sh"), report);
    assert!(told.contains("; st=$?\ncheck \"longest of two\""), "{told}");
    assert!(told.contains("check \"exit status 0\" \"0\" \"$st\"\n\nbad_case 'a word"), "{told}");
    assert!(!told.contains("fails=0") && !told.contains("status=$?"), "{told}");
}

#[test]
fn no_more_than_three_checks_are_shown_and_each_once() {
    let many = "FAIL - longest of two\nFAIL - longest of two\nFAIL - exit status 0\n\
                FAIL - empty input empty output, exit 0\nFAIL - a word is invalid\n";
    let told = focus(&sealed("tests/sealed/test_longest.sh"), many);
    assert_eq!(told.matches("check \"longest of two\"").count(), 2, "its own and above: {told}");
    assert!(told.contains("empty input empty output") && !told.contains("bad_case"), "{told}");
}

#[test]
fn a_report_that_names_no_check_of_a_shell_test_adds_nothing() {
    let shell = sealed("tests/sealed/test_longest.sh");
    assert_eq!(focus(&shell, "FAILED tests/sealed/test_longest.sh\nok - longest of two\n"), "");
    assert_eq!(focus(&shell, "FAIL - a check the test does not hold\nFAIL - \n"), "");
    let python = sealed("tests/sealed/test_longest.py");
    assert_eq!(focus(&python, "FAIL - exit status 0\n"), "");
}

/// Fails the sealed test of the adder and names its first check as failed.
const NAMED: &str = "FILE: src/add.sh\n```\necho 'FAIL - $(sh src/add.sh 2 3)' >&2\n```\n";

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn the_next_attempt_of_a_run_is_told_the_lines() {
    let mut engine = script(&[NAMED, GOOD]);
    let (outcome, _s) = run(&mut engine, &config(false));
    assert!(outcome.unwrap_or_else(|e| panic!("{e}")).shipped);
    let told = &engine.shown("coder")[1];
    assert!(told.contains(&format!("{HEAD}[ \"$(sh src/add.sh 2 3)\" = 5 ]")), "{told}");
}
