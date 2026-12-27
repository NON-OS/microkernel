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

//! A coder that answers a failed attempt with an edit of the file it last
//! wrote, which the worktree no longer has, means that file with the edit:
//! it is applied to the file as the earlier attempt left it. An edit that
//! applies to no attempt is still no edit, and the coder is told so.

use std::fs;

use agent_graph::event::{Event, Why};

use crate::project::{config, log, run, script, APPROVE, BAD, GOOD};
use crate::script::Script;

/// The line BAD wrote, edited into the one GOOD writes.
const FIX: &str = "EDIT: src/add.sh\n```\n<<<<<<< SEARCH\necho $(($1 - $2))\n=======\n\
echo $(($1 + $2))\n>>>>>>> REPLACE\n```\n";
/// An edit of a line no attempt wrote.
const LOST: &str = "EDIT: src/add.sh\n```\n<<<<<<< SEARCH\necho $(($1 * $2))\n=======\n\
echo $(($1 + $2))\n>>>>>>> REPLACE\n```\n";

fn rewinds(s: &crate::scratch::Scratch) -> Vec<Why> {
    let why = |r: &agent_graph::event::Record| match r.event {
        Event::Rewound { why, .. } => Some(why),
        _ => None,
    };
    log(s.path()).iter().filter_map(why).collect()
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn an_edit_of_the_file_the_last_attempt_wrote_is_applied_to_it() {
    let mut engine = script(&[BAD, FIX]);
    let (outcome, s) = run(&mut engine, &config(false));
    let outcome = outcome.unwrap_or_else(|e| panic!("{e}"));
    assert!(outcome.shipped, "the edit of the failed file is the fix");
    assert_eq!(rewinds(&s), [Why::Red], "one failed attempt, and no attempt lost to the edit");
    let shipped = fs::read_to_string(s.path().join("run/package/tree/src/add.sh"));
    assert_eq!(shipped.unwrap_or_default(), "echo $(($1 + $2))\n");
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn the_latest_attempt_the_edit_applies_to_is_the_one_edited() {
    let noted = "FILE: src/add.sh\n```\n# adds\necho $(($1 - $2))\n```\n";
    let mut engine = script(&[BAD, noted, FIX]);
    let mut cfg = config(false);
    cfg.limit.set(agent_graph::Unit::Attempts, 4);
    let (outcome, s) = run(&mut engine, &cfg);
    assert!(outcome.unwrap_or_else(|e| panic!("{e}")).shipped);
    let shipped = fs::read_to_string(s.path().join("run/package/tree/src/add.sh"));
    assert_eq!(shipped.unwrap_or_default(), "# adds\necho $(($1 + $2))\n");
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn the_edit_reaches_past_an_attempt_that_wrote_nothing() {
    let mut engine = script(&[BAD, "I am not sure what to change.", FIX]);
    let (outcome, s) = run(&mut engine, &config(false));
    assert!(outcome.unwrap_or_else(|e| panic!("{e}")).shipped);
    assert_eq!(rewinds(&s), [Why::Red, Why::Stuck]);
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn an_edit_that_applies_to_no_attempt_is_still_no_edit() {
    let mut engine = script(&[BAD, LOST, GOOD]);
    let (outcome, s) = run(&mut engine, &config(false));
    assert!(outcome.unwrap_or_else(|e| panic!("{e}")).shipped);
    assert_eq!(rewinds(&s), [Why::Red, Why::Stuck]);
    let told = &engine.shown("coder")[2];
    assert!(told.contains("These EDIT hunks did not apply"), "{told}");
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn an_edit_of_a_file_the_task_names_takes_the_place_of_its_folder() {
    // The worktree holds an empty folder at a file the task names as what
    // it writes, for the box to bind; the edit is written in its place.
    let plan =
        "task add the adding script\nwrites add src/add.sh\nproves add tests/sealed/test_add.sh\n";
    let mut engine = Script::default().answer("planner", plan).answer("reviewer", APPROVE);
    engine = engine.answer("coder", BAD).answer("coder", FIX);
    let (outcome, s) = run(&mut engine, &config(false));
    assert!(outcome.unwrap_or_else(|e| panic!("{e}")).shipped);
    assert_eq!(rewinds(&s), [Why::Red]);
}
