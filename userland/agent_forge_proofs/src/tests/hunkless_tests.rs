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

//! An EDIT block that holds no hunk changes nothing, and the next attempt
//! is told so by name; one written as a unified diff is applied to the
//! file the last attempt wrote, as a block of SEARCH hunks is.

use agent_forge::agents::hunkless;
use agent_graph::event::{Event, Why};

use crate::project::{config, log, run, script, BAD, GOOD};

/// The line BAD wrote, given whole in an EDIT block, with no hunk.
const BARE: &str = "EDIT: src/add.sh\n```\necho $(($1 + $2))\n```\n";
/// The line BAD wrote, edited into the one GOOD writes, as a unified diff.
const DIFF: &str = "EDIT: src/add.sh\n```diff\n--- a/src/add.sh\n+++ b/src/add.sh\n\
@@ -1 +1 @@\n-echo $(($1 - $2))\n+echo $(($1 + $2))\n```\n";

fn rewinds(s: &crate::scratch::Scratch) -> Vec<Why> {
    let why = |r: &agent_graph::event::Record| match r.event {
        Event::Rewound { why, .. } => Some(why),
        _ => None,
    };
    log(s.path()).iter().filter_map(why).collect()
}

#[test]
fn an_edit_block_with_no_hunk_is_named_to_the_next_attempt() {
    let mut engine = script(&[BAD, BARE, GOOD]);
    let (outcome, _s) = run(&mut engine, &config(false));
    assert!(outcome.unwrap_or_else(|e| panic!("{e}")).shipped);
    let told = &engine.shown("coder")[2];
    assert!(
        told.contains("These EDIT blocks held no hunk and changed nothing: src/add.sh."),
        "{told}"
    );
}

#[test]
fn a_unified_diff_of_the_last_attempt_is_the_fix() {
    let mut engine = script(&[BAD, DIFF]);
    let (outcome, s) = run(&mut engine, &config(false));
    assert!(outcome.unwrap_or_else(|e| panic!("{e}")).shipped, "the diff is the fix");
    assert_eq!(rewinds(&s), [Why::Red], "one failed attempt, and no attempt lost to the diff");
}

#[test]
fn only_a_path_no_block_of_which_holds_a_hunk_is_hunkless() {
    let answer =
        format!("{BARE}EDIT: src/b.sh\n```\nx\n```\n{DIFF}{BARE}EDIT: src/b.sh\n```\ny\n```\n");
    assert_eq!(hunkless(&answer), ["src/b.sh"]);
    assert!(hunkless(DIFF).is_empty());
}
