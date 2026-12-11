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
use agent_graph::Unit;

use crate::project::{config, run, script, BAD, GOOD};

/// Fails the sealed test; its report names three checks passed, one failed.
const NEAR: &str = "FILE: src/add.sh\n```\nfor c in a b c; do echo \"ok - $c\" >&2; done\n\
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
}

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
