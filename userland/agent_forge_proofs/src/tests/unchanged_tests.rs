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

//! An answer that changes nothing is told for what it is. An edit whose
//! REPLACE lines are its SEARCH lines leaves the file as it was, and the
//! next attempt is told that, not that it made the failed change again
//! and no more. A write of a sealed test is told as that, not as a file
//! outside the folders of the task.

use crate::project::{config, run, script, BAD, CHEAT, GOOD, SEALED};

/// An edit that asks for the line BAD already wrote.
const SAME: &str = "EDIT: src/add.sh\n```\n<<<<<<< SEARCH\necho $(($1 - $2))\n=======\n\
echo $(($1 - $2))\n>>>>>>> REPLACE\n```\n";
/// A write of the sealed test alone.
const TEST_ONLY: &str = "FILE: tests/sealed/test_add.sh\n```\ntrue\n```\n";

const NOTHING: &str = "These EDIT blocks changed nothing";
const FIXED: &str = "The sealed tests are fixed and were not changed: ";

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn an_edit_that_changes_nothing_is_told_as_that() {
    let mut engine = script(&[BAD, SAME, GOOD]);
    let (outcome, _dir) = run(&mut engine, &config(false));
    assert!(outcome.unwrap_or_else(|e| panic!("{e}")).shipped);
    let shown = engine.shown("coder");
    assert!(shown[2].contains(&format!("{NOTHING}, since")), "{}", shown[2]);
    assert!(shown[2].contains("REPLACE lines are their SEARCH lines: src/add.sh."), "{}", shown[2]);
    assert!(!shown[2].contains("did not apply"), "the hunk is in the file: {}", shown[2]);
    assert!(shown[2].contains("What the attempt before was told still stands"), "{}", shown[2]);
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn an_edit_that_changes_a_line_is_not_told_so() {
    let fix = SAME.replacen("=======\necho $(($1 - $2))", "=======\necho $(($1 + $2))", 1);
    let mut engine = script(&[BAD, &fix]);
    let (outcome, _dir) = run(&mut engine, &config(false));
    assert!(outcome.unwrap_or_else(|e| panic!("{e}")).shipped);
    assert!(engine.shown("coder").iter().all(|s| !s.contains(NOTHING)));
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn a_write_of_a_sealed_test_is_told_as_that() {
    let mut engine = script(&[TEST_ONLY, GOOD]);
    let (outcome, _dir) = run(&mut engine, &config(false));
    assert!(outcome.unwrap_or_else(|e| panic!("{e}")).shipped);
    let told = &engine.shown("coder")[1];
    assert!(told.contains(&format!("{FIXED}{SEALED}.")), "{told}");
    assert!(!told.contains("outside the folders"), "{told}");
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn a_sealed_test_written_beside_a_wrong_file_is_told_with_the_failure() {
    let mut engine = script(&[CHEAT, GOOD]);
    let (outcome, _dir) = run(&mut engine, &config(false));
    assert!(outcome.unwrap_or_else(|e| panic!("{e}")).shipped);
    let told = &engine.shown("coder")[1];
    assert!(told.contains(&format!("{FIXED}{SEALED}.")), "{told}");
    assert!(!told.contains("outside the folders"), "{told}");
}
