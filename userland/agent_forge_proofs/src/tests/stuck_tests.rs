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
//! A coder that answers with nothing to change twice in a row repeats the
//! same empty change, as a coder that writes a failed change again does:
//! the next attempt is asked warmer, of the larger coder where there is
//! one, and told to write the file in full, and the loop guard ends a task
//! that keeps on, so its attempts are not spent on answers that do nothing.
//! An edit that asks for the lines it searches, after a failure, offers
//! the failed code again and is a repeat at once.

use agent_forge::agents::{MEND, WHOLE};
use agent_graph::Unit;

use super::close_tests::NEAR;

use crate::project::{config, run, script, BAD, GOOD};
use crate::script::Script;

const EMPTY: &str = "I am not sure what to change.";
const TWICE: &str = "Twice now an answer changed nothing.";

fn coders(engine: &Script) -> Vec<String> {
    engine.asked.iter().map(|(m, _)| m.clone()).filter(|m| m.starts_with("coder")).collect()
}

#[test]
fn a_second_empty_answer_asks_the_larger_coder_warmer() {
    let mut cfg = config(false);
    cfg.coder_up = Some("coder-up".into());
    cfg.limit.set(Unit::Attempts, 4);
    let mut engine = script(&[BAD, EMPTY, EMPTY]).answer("coder-up", GOOD);
    let (outcome, _s) = run(&mut engine, &cfg);
    assert!(outcome.unwrap_or_else(|e| panic!("{e}")).shipped);
    assert_eq!(coders(&engine), ["coder", "coder", "coder", "coder-up"]);
    let up = &engine.shown("coder-up")[0];
    assert!(up.contains(TWICE) && up.contains("The tests failed:"), "{up}");
    let warm: Vec<u32> =
        engine.warmth.iter().filter(|(m, _)| m == "coder-up").map(|w| w.1).collect();
    assert_eq!(warm, [1000], "a repeat is asked at the hottest warmth");
    let once = &engine.shown("coder")[2];
    assert!(!once.contains(TWICE), "one empty answer is no repeat: {once}");
}

#[test]
fn the_loop_guard_ends_a_task_that_keeps_answering_nothing() {
    let mut cfg = config(false);
    cfg.limit.set(Unit::Attempts, 6);
    let mut engine = script(&[BAD, EMPTY, EMPTY, EMPTY, EMPTY, GOOD]);
    let (outcome, _s) = run(&mut engine, &cfg);
    assert!(!outcome.unwrap_or_else(|e| panic!("{e}")).shipped);
    assert_eq!(coders(&engine).len(), 4, "the third empty answer in a row ends it");
}

#[test]
fn a_coder_asked_for_the_whole_file_is_not_also_asked_for_an_edit() {
    let mut cfg = config(false);
    cfg.limit.set(Unit::Attempts, 4);
    let mut engine = script(&[NEAR, EMPTY, EMPTY, GOOD]);
    let (outcome, _s) = run(&mut engine, &cfg);
    assert!(outcome.unwrap_or_else(|e| panic!("{e}")).shipped);
    let shown = engine.shown("coder");
    assert!(shown[1].contains(MEND) && !shown[1].contains(TWICE), "{}", shown[1]);
    let twice = &shown[3];
    assert!(twice.contains(TWICE) && twice.contains(WHOLE), "{twice}");
    assert!(!twice.contains(MEND), "two asks that disagree: {twice}");
}

#[test]
fn an_edit_that_changes_nothing_after_a_failure_asks_the_larger_coder() {
    let mut cfg = config(false);
    cfg.coder_up = Some("coder-up".into());
    cfg.limit.set(Unit::Attempts, 4);
    let echo = "EDIT: src/add.sh\n```\n<<<<<<< SEARCH\necho $(($1 - $2))\n=======\n\
                echo $(($1 - $2))\n>>>>>>> REPLACE\n```\n";
    let mut engine = script(&[BAD, echo]).answer("coder-up", GOOD);
    let (outcome, _s) = run(&mut engine, &cfg);
    assert!(outcome.unwrap_or_else(|e| panic!("{e}")).shipped);
    assert_eq!(coders(&engine), ["coder", "coder", "coder-up"]);
    let up = &engine.shown("coder-up")[0];
    assert!(up.contains("changed nothing") && !up.contains(TWICE), "{up}");
    let mut engine = script(&[echo, GOOD]);
    let (outcome, _s) = run(&mut engine, &cfg);
    assert!(outcome.unwrap_or_else(|e| panic!("{e}")).shipped);
    assert_eq!(coders(&engine), ["coder", "coder"], "with no failure before, no repeat");
    let tried = format!("{echo}EDIT: src/sub.sh\n```\n<<<<<<< SEARCH\nnot there\n=======\nx\n>>>>>>> REPLACE\n```\n");
    let mut engine = script(&[BAD, &tried]).answer("coder", GOOD);
    let (outcome, _s) = run(&mut engine, &cfg);
    assert!(outcome.unwrap_or_else(|e| panic!("{e}")).shipped);
    assert_eq!(coders(&engine), ["coder", "coder", "coder"], "an edit that missed tried");
}

#[test]
fn a_repeat_shown_no_code_is_asked_for_the_files_not_an_edit_of_them() {
    let mut cfg = config(false);
    cfg.limit.set(Unit::Attempts, 4);
    let mut engine = script(&[NEAR, NEAR, GOOD]);
    let (outcome, _s) = run(&mut engine, &cfg);
    assert!(outcome.unwrap_or_else(|e| panic!("{e}")).shipped);
    let after = &engine.shown("coder")[2];
    assert!(after.contains("You made the same change") && !after.contains("It wrote:"), "{after}");
    assert!(after.contains(WHOLE) && !after.contains(MEND), "two asks that disagree: {after}");
}
