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

//! After an attempt that came close the coder is asked for an edit, not
//! for the file again, and the edit lands on the file it was shown even
//! when a later attempt, put aside, holds the same lines.

use std::fs;

use agent_forge::agents::{close, MEND, WHOLE};
use agent_forge::forge::Built;
use agent_graph::Unit;

use super::new_tests::{made, CODE, PLAN};
use crate::project::{config, run, script, APPROVE, BAD, GOOD};
use crate::script::Script;

/// Fails the sealed test; its report names three checks passed, one failed.
pub const NEAR: &str = "FILE: src/add.sh\n```\nfor c in a b c; do echo \"ok - $c\" >&2; done\n\
                    echo 'FAIL - one' >&2\necho $(($1 - $2))\n```\n";
/// Fails it and names three failed checks; the edit would not mend it.
const FAR: &str = "FILE: src/add.sh\n```\nfor c in a b c; do echo \"FAIL - $c\" >&2; done\n\
                   exit 3\necho $(($1 - $2))\n```\n";
/// An edit of a line both wrote.
const FIX: &str = "EDIT: src/add.sh\n```\n<<<<<<< SEARCH\necho $(($1 - $2))\n=======\n\
                   echo $(($1 + $2))\n>>>>>>> REPLACE\n```\n";

#[test]
fn close_is_some_checks_failed_and_most_passed() {
    let told = |report: &str| {
        format!("It wrote:\nFILE: a\n```\nok - x\n```\n\nThe tests failed:\n{report}")
    };
    assert!(close(&told("FAILED t.sh\nok - a\nok - b\n  ok - c\nFAIL - d\n  expected: [1]\n")));
    assert!(close(&told("ok 1 - a\nok 2 - b\nok 3 - c\nnot ok 4 - d\nnot ok 5 - e\n")));
    assert!(!close(&told("ok - a\nok - b\nFAIL - d\n")), "two passed is not most");
    assert!(!close(&told("ok - a\nok - b\nok - c\nFAIL - d\nFAIL - e\nFAIL - f\n")));
    assert!(!close(&told("ok - a\nok - b\nok - c\nFAILED t.sh\n")), "no check is named as failed");
    assert!(!close("It wrote:\nok - a\nok - b\nok - c\nFAIL - d\n"), "there is no report");
    let ends = |with: &str| told(&format!("FAILED t.py\nE  assert 2 == 3\n===== {with} =====\n"));
    assert!(close(&ends("1 failed, 3 passed in 0.02s")), "the counts a pytest run ends with");
    assert!(close(&ends("2 failed, 7 passed, 1 warning in 1.40s")));
    assert!(!close(&ends("1 failed, 2 passed in 0.02s")), "two passed is not most");
    assert!(!close(&ends("3 failed, 9 passed in 0.02s")));
    assert!(!close(&ends("1 failed, 5 passed, 1 error in 0.02s")), "an error is never close");
    assert!(!close(&ends("1 failed, 3 passed in the end")), "not the line a run ends with");
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn a_python_attempt_that_came_close_is_asked_for_an_edit() {
    let s = crate::scratch::Scratch::new("close-py");
    let test = "from double import double\n\ndef test_two():\n    assert double(2) == 4\n\n\
                def test_zero():\n    assert double(0) == 0\n\n\
                def test_minus():\n    assert double(-3) == -6\n\n\
                def test_big():\n    assert double(500) == 1000\n";
    let spec = format!(
        "FILE: SPEC.md\n```\ndouble(n) is 2 * n\n```\nFILE: tests/sealed/test_double.py\n```\n{test}```\n"
    );
    let near =
        "FILE: src/double.py\n```\ndef double(n):\n    return 2 * n if n < 100 else n\n```\n";
    let mut engine = Script::default().answer("planner", &spec).answer("planner", PLAN);
    engine = engine.answer("coder", near).answer("coder", CODE).answer("reviewer", APPROVE);
    let (built, _) = made(&mut engine, &s.path().join("double"), true);
    assert!(matches!(built, Some(Built::Ran { ref outcome, .. }) if outcome.shipped), "{built:?}");
    let told = &engine.shown("coder")[1];
    assert!(told.contains("1 failed, 3 passed") && told.contains(MEND), "{told}");
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn a_close_attempt_is_followed_by_an_ask_for_an_edit_and_a_far_one_for_the_file() {
    let mut engine = script(&[NEAR, GOOD]);
    assert!(run(&mut engine, &config(false)).0.unwrap_or_else(|e| panic!("{e}")).shipped);
    let told = &engine.shown("coder")[1];
    assert!(told.contains(MEND) && !told.contains(WHOLE), "{told}");
    let mut engine = script(&[BAD, GOOD]);
    assert!(run(&mut engine, &config(false)).0.unwrap_or_else(|e| panic!("{e}")).shipped);
    let told = &engine.shown("coder")[1];
    assert!(told.contains(WHOLE) && !told.contains(MEND), "{told}");
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn the_edit_lands_on_the_file_that_was_shown_not_on_the_latest() {
    let mut engine = script(&[NEAR, FAR, FIX]);
    let mut cfg = config(false);
    cfg.limit.set(Unit::Attempts, 4);
    let (outcome, s) = run(&mut engine, &cfg);
    assert!(outcome.unwrap_or_else(|e| panic!("{e}")).shipped, "the near file, mended, passes");
    let told = &engine.shown("coder")[2];
    assert!(told.contains("put aside") && told.contains(MEND), "{told}");
    let shipped = fs::read_to_string(s.path().join("run/package/tree/src/add.sh"));
    let shipped = shipped.unwrap_or_default();
    assert!(shipped.contains("ok - $c") && shipped.ends_with("echo $(($1 + $2))\n"), "{shipped}");
}
