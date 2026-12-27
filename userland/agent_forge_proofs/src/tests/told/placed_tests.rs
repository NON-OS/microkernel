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

//! A hunk whose search lines are at more than one place of its file is told
//! each place, with the nearest line above it that occurs once in the file:
//! what 47-calc-rpc did three times with a check that each method repeats.

use agent_forge::forge::Applied;
use agent_graph::Unit;

use crate::project::{config, run, script, GOOD};

const TWICE: &str = "FILE: src/add.sh\n```\nif [ \"$1\" ]; then\n  r=$(($1 - $2))\nfi\n\
                     if [ \"$2\" ]; then\n  r=$(($1 - $2))\nfi\necho $r\n```\n";
const EDIT: &str =
    "EDIT: src/add.sh\n```\n<<<<<<< SEARCH\nr=$(($1 - $2))\n=======\nr=$(($1 + $2))\n>>>>>>> REPLACE\n```\n";

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn a_hunk_found_twice_is_told_each_place_and_where_to_start() {
    let mut engine = script(&[TWICE, EDIT, GOOD]);
    let (outcome, _s) = run(&mut engine, &config(false));
    assert!(outcome.unwrap_or_else(|e| panic!("{e}")).shipped);
    let told = &engine.shown("coder")[2];
    let want = "Hunk 1 of the edit of src/add.sh searches for lines found at 2 places of it, \
                lines 2 and 5.";
    assert!(told.contains(want), "{told}");
    assert!(told.contains("\nline 2: start at line 1: if [ \"$1\" ]; then\n"), "{told}");
    assert!(told.contains("\nline 5: start at line 4: if [ \"$2\" ]; then\n"), "{told}");
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn a_hunk_found_twice_in_the_file_it_just_wrote_is_told_each_place() {
    let both = format!("{TWICE}{EDIT}");
    let mut engine = script(&[&both, GOOD]);
    let (outcome, _s) = run(&mut engine, &config(false));
    assert!(outcome.unwrap_or_else(|e| panic!("{e}")).shipped);
    let told = &engine.shown("coder")[1];
    assert!(told.contains("found at 2 places of it, lines 2 and 5."), "{told}");
    assert!(told.contains("\nline 5: start at line 4: if [ \"$2\" ]; then\n"), "{told}");
}

/// Fails one check, with a line written twice.
const NEAR: &str = "FILE: src/add.sh\n```\necho 'FAIL - one' >&2\nr=1\necho near\nr=1\n```\n";
/// Fails three checks, with no such line.
const FAR: &str = "FILE: src/add.sh\n```\nfor c in a b c; do echo \"FAIL - $c\" >&2; done\n```\n";

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn the_places_are_of_the_file_the_coder_was_shown_not_the_latest() {
    let edit = "EDIT: src/add.sh\n```\n<<<<<<< SEARCH\nr=1\n=======\nr=2\n>>>>>>> REPLACE\n```\n";
    let mut engine = script(&[NEAR, FAR, edit, GOOD]);
    let mut cfg = config(false);
    cfg.limit.set(Unit::Attempts, 4);
    let (outcome, _s) = run(&mut engine, &cfg);
    assert!(outcome.unwrap_or_else(|e| panic!("{e}")).shipped);
    let told = &engine.shown("coder")[3];
    assert!(told.contains("found at 2 places of it, lines 2 and 4."), "{told}");
    assert!(told.contains("\nline 4: start at line 3: echo near\n"), "{told}");
}

fn told(old: &str, search: &str) -> String {
    let mut a = Applied::default();
    a.miss("s.py".into(), 2, search, &[], Some(old));
    a.told()
}

#[test]
fn the_places_skip_blank_and_repeated_lines_above_them() {
    let old = "def a():\n    x = 1\n\n    if x:\n        y()\ndef b():\n    if x:\n        y()\n\
               def c():\n    pass\n    if x:\n        y()\n";
    let said = told(old, "if x:\n    y()\n");
    assert_eq!(told(old, "\n    if x:\n        y()\n"), said);
    assert!(said.contains("Hunk 3 of the edit of s.py"), "{said}");
    assert!(said.contains("at 3 places of it, lines 4, 7 and 11."), "{said}");
    assert!(said.contains("\nline 4: start at line 2: x = 1\n"), "{said}");
    assert!(said.contains("\nline 7: start at line 6: def b():\n"), "{said}");
    assert!(said.contains("\nline 11: start at line 10: pass\n"), "{said}");
}

#[test]
fn a_place_with_no_single_line_above_it_asks_for_the_whole_file() {
    let said = told("go\ngo\nstop\n", "go\n");
    assert!(said.contains("lines 1 and 2."), "{said}");
    assert!(
        said.ends_with(
            "line 1: write the whole file with FILE:\n\
                            line 2: write the whole file with FILE:\n"
        ),
        "{said}"
    );
}

#[test]
fn a_hunk_at_one_place_or_none_is_told_only_that_it_missed() {
    let alone = told("a\nb\nc\n", "b\nc\n");
    let nowhere = told("a\nb\n", "a\nb\nc\nd\n");
    let blank = told("a\n \n \nb\n \n \n", " \n \n");
    let mut a = Applied::default();
    a.miss("s.py".into(), 0, "a\n", &[], None);
    for said in [alone, nowhere, blank, a.told()] {
        assert!(said.contains("did not apply") && !said.contains("places"), "{said}");
    }
}
