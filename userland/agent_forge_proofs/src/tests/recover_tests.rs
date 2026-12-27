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

//! A broken task recovers on its own from what its failure said; the loop
//! guard ends one that repeats itself; a rejection is retried; a task that
//! spends past its tokens ends.

use agent_graph::event::{Event, Spent, Why};
use agent_graph::Unit;

use crate::project::{config, log, run, script, APPROVE, BAD, GOOD, PLAN};
use crate::script::Script;

const GOOD_AGAIN: &str = "FILE: src/add.sh\n```\necho $(( $1 + $2 ))\n```\n";

fn kinds(records: &[agent_graph::event::Record]) -> Vec<u8> {
    records.iter().map(|r| r.event.kind()).collect()
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn a_broken_task_recovers_on_its_own() {
    let mut engine = script(&[BAD, GOOD]);
    let (outcome, dir) = run(&mut engine, &config(false));
    assert!(outcome.unwrap_or_else(|e| panic!("{e}")).shipped);
    let records = log(dir.path());
    let rewound =
        records.iter().position(|r| matches!(r.event, Event::Rewound { why: Why::Red, .. }));
    let merged = records.iter().position(|r| matches!(r.event, Event::Merged { .. }));
    assert!(rewound < merged && rewound.is_some(), "{:?}", kinds(&records));
    let second = &engine.shown("coder")[1];
    assert!(
        second.contains("$1 - $2") && second.contains("FAILED tests/sealed/test_add.sh"),
        "{second}"
    );
    // The retry starts from the green tree, and is told so: an answer with
    // only the file it changed would lose the rest.
    assert!(second.contains("nothing it wrote is kept") && second.contains("every file"));
    // The plan has one task, so the coder is told it is the whole project.
    assert!(second.contains("the project's only task: write all of the project"));
    assert_eq!(agent_forge::agents::titled(b"the lexer", 2), "the lexer");
}

#[test]
fn the_loop_guard_ends_a_task_that_repeats_its_failure() {
    let mut engine = script(&[BAD]);
    let (outcome, dir) = run(&mut engine, &config(false));
    assert!(!outcome.unwrap_or_else(|e| panic!("{e}")).shipped);
    let records = log(dir.path());
    let repeats = records.iter().filter(|r| matches!(r.event, Event::Repeat { .. })).count();
    assert_eq!(repeats, 2);
    assert!(matches!(
        records.last().map(|r| &r.event),
        Some(Event::Exhausted { spent: Spent::Loop })
    ));
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn a_rejected_change_is_rewound_and_retried() {
    let mut engine = Script::default()
        .answer("planner", PLAN)
        .answer("reviewer", "REJECT\nit reads oddly")
        .answer("reviewer", APPROVE)
        .answer("coder", GOOD)
        .answer("coder", GOOD_AGAIN);
    let (outcome, dir) = run(&mut engine, &config(false));
    assert!(outcome.unwrap_or_else(|e| panic!("{e}")).shipped);
    let records = log(dir.path());
    assert!(records.iter().any(|r| matches!(r.event, Event::Rewound { why: Why::Rejected, .. })));
    assert!(engine.shown("coder")[1].contains("The reviewer rejected it"));
}

#[test]
fn a_task_past_its_tokens_ends() {
    let mut cfg = config(false);
    cfg.limit.set(Unit::Tokens, 150);
    let mut engine = script(&[GOOD]);
    let (outcome, dir) = run(&mut engine, &cfg);
    assert!(!outcome.unwrap_or_else(|e| panic!("{e}")).shipped);
    let records = log(dir.path());
    let last = records.last().map(|r| r.event.clone());
    assert_eq!(last, Some(Event::Exhausted { spent: Spent::Unit(Unit::Tokens) }));
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn a_retry_is_told_which_of_its_files_were_refused() {
    let outside = format!("{BAD}FILE: lib/helper.sh\n```\ntrue\n```\n");
    let mut engine = script(&[&outside, GOOD]);
    let (outcome, _dir) = run(&mut engine, &config(false));
    assert!(outcome.unwrap_or_else(|e| panic!("{e}")).shipped);
    let second = &engine.shown("coder")[1];
    assert!(second.contains("outside the folders of this task and were not written: lib/helper.sh"));
}
