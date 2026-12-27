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
//! A coder that repeats a change that came close is shown that code again
//! and asked for an edit of it, not to write it again from the start; a
//! change far from passing, repeated, is still left out.

use agent_forge::agents::{repeated, MEND, WHOLE};
use agent_graph::Unit;

use super::close_tests::NEAR;
use crate::project::{config, run, script, BAD, GOOD};

/// Mends the line NEAR got wrong.
const FIX: &str = "EDIT: src/add.sh\n```\n<<<<<<< SEARCH\necho $(($1 - $2))\n=======\n\
                   echo $(($1 + $2))\n>>>>>>> REPLACE\n```\n";

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn a_close_change_repeated_is_shown_again_for_an_edit() {
    let mut cfg = config(false);
    cfg.limit.set(Unit::Attempts, 4);
    let mut engine = script(&[NEAR, NEAR, FIX]);
    let (outcome, _dir) = run(&mut engine, &cfg);
    assert!(outcome.unwrap_or_else(|e| panic!("{e}")).shipped, "the mended file passes");
    let told = &engine.shown("coder")[2];
    assert!(told.contains("same change as an attempt that failed"), "{told}");
    assert!(told.contains("ok - $c") && told.contains(MEND), "the close code is shown: {told}");
    assert!(!told.contains("from the start") && !told.contains(WHOLE), "{told}");
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn a_far_change_repeated_is_left_out() {
    let mut cfg = config(false);
    cfg.limit.set(Unit::Attempts, 4);
    let mut engine = script(&[BAD, BAD, GOOD]);
    let (outcome, _dir) = run(&mut engine, &cfg);
    assert!(outcome.unwrap_or_else(|e| panic!("{e}")).shipped);
    let told = &engine.shown("coder")[2];
    assert!(told.contains("from the start") && !told.contains("echo $(($1 - $2))"), "{told}");
    assert!(told.contains(WHOLE) && !told.contains(MEND), "two asks that disagree: {told}");
}

#[test]
fn with_nothing_told_before_a_repeat_asks_for_another_way() {
    let said = repeated(None);
    assert!(said.starts_with("You made the same change") && said.contains("from the start"));
    assert!(!said.contains("failed so"), "{said}");
}
