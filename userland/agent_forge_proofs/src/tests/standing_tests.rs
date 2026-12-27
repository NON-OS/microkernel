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

//! An attempt that changes nothing does not erase what the attempt before
//! it failed with: the next attempt is told both, and the failure once
//! only however many empty attempts lie between.

use agent_graph::Unit;

use crate::project::{config, run, script, BAD, GOOD};

const EMPTY: &str = "I am not sure what to change.";
const STANDS: &str = "What the attempt before was told still stands:";

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn the_failure_is_still_told_after_an_attempt_that_wrote_nothing() {
    let mut engine = script(&[BAD, EMPTY, GOOD]);
    let (outcome, _s) = run(&mut engine, &config(false));
    assert!(outcome.unwrap_or_else(|e| panic!("{e}")).shipped);
    let told = &engine.shown("coder")[2];
    assert!(told.contains("You wrote no file."), "{told}");
    assert!(told.contains(STANDS) && told.contains("The tests failed:"), "{told}");
    assert!(told.contains("echo $(($1 - $2))"), "the failed file is still shown: {told}");
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn it_is_passed_on_once_through_two_empty_attempts() {
    let mut engine = script(&[BAD, EMPTY, EMPTY, GOOD]);
    let mut cfg = config(false);
    cfg.limit.set(Unit::Attempts, 4);
    let (outcome, _s) = run(&mut engine, &cfg);
    assert!(outcome.unwrap_or_else(|e| panic!("{e}")).shipped);
    let told = &engine.shown("coder")[3];
    assert_eq!(told.matches(STANDS).count(), 1, "{told}");
    assert_eq!(told.matches("The tests failed:").count(), 1, "{told}");
    assert_eq!(told.matches("You wrote no file.").count(), 1, "{told}");
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn a_first_attempt_that_wrote_nothing_has_nothing_to_pass_on() {
    let mut engine = script(&[EMPTY, GOOD]);
    let (outcome, _s) = run(&mut engine, &config(false));
    assert!(outcome.unwrap_or_else(|e| panic!("{e}")).shipped);
    let told = &engine.shown("coder")[1];
    assert!(told.contains("You wrote no file.") && !told.contains(STANDS), "{told}");
}
