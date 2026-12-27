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

//! A run taken up does not ask twice for the answer the stopped attempt
//! had got: stopped at its review, the attempt that follows takes the
//! change the coder had written, at no tokens, and the run ships with no
//! question to the coder. Only the same question, word for word, is
//! answered so; an attempt that failed on its own is asked again.

use std::fs;
use std::panic::{catch_unwind, AssertUnwindSafe};

use agent_graph::event::Event;

use agent_forge::purse::HostKeyring;

use super::progress_tests::{hear, heard};
use super::resume_tests::{go, go_paying, Crash};
use crate::project::{config, log, script, BAD, GOOD};
use crate::scratch::Scratch;

/// A run stopped at its third question: the review of a green change.
fn stopped_at_the_review(name: &str) -> Scratch {
    let s = Scratch::new(name);
    let mut first = script(&[GOOD]);
    let down = catch_unwind(AssertUnwindSafe(|| {
        go(&mut Crash { inner: &mut first, left: 3 }, s.path(), false)
    }));
    assert!(down.is_err(), "the machine went down");
    s
}

/// The file of `talk/` whose name ends with `end`.
fn talk(s: &Scratch, end: &str) -> std::path::PathBuf {
    let all = fs::read_dir(s.path().join("run/talk")).unwrap_or_else(|e| panic!("{e}"));
    let mut paths = all.flatten().map(|e| e.path());
    paths.find(|p| p.to_string_lossy().ends_with(end)).unwrap_or_else(|| panic!("no {end}"))
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn the_answer_of_the_stopped_attempt_is_not_asked_for_again() {
    let s = stopped_at_the_review("kept");
    let (mut second, mut cfg) = (script(&[BAD]), config(false));
    cfg.say = Some(hear);
    let o = go_paying(&mut second, s.path(), true, &cfg, &mut HostKeyring::default())
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(o.shipped, "the change the stopped attempt wrote is the one that ships");
    let said = heard().join("\n");
    let want = "task 1, attempt 1: stopped with the machine, put back\n\
                task 1, attempt 2: the coder is writing\n  \
                the answer the stopped attempt got is used again\n";
    assert!(said.starts_with(want), "{said}");
    assert!(second.shown("coder").is_empty(), "the coder is not asked");
    let shipped = fs::read_to_string(s.path().join("run/package/tree/src/add.sh"));
    assert_eq!(shipped.unwrap_or_default(), "echo $(($1 + $2))\n");
    let used: Vec<(u16, u64)> = log(s.path())
        .iter()
        .filter_map(|r| match r.event {
            Event::Used { tokens, .. } if r.attempt == 2 => Some((r.attempt, tokens)),
            _ => None,
        })
        .collect();
    assert_eq!(used.first(), Some(&(2, 0)), "the kept answer costs no tokens: {used:?}");
    let kept = fs::read_to_string(talk(&s, "-coder-add-2.txt")).unwrap_or_default();
    assert!(kept.contains("=== answer\nFILE: src/add.sh"), "it is kept again");
    assert_eq!(kept.matches("=== model\n").count(), 1, "the model is not read as answer: {kept}");
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn another_question_is_asked_of_the_model() {
    let s = stopped_at_the_review("kept-other");
    let talk = talk(&s, "-coder-add-1.txt");
    let text = fs::read_to_string(&talk).unwrap_or_else(|e| panic!("{e}"));
    fs::write(&talk, text.replacen("=== system\n", "=== system\nBe brief. ", 1))
        .unwrap_or_else(|e| panic!("{e}"));
    let mut second = script(&[GOOD]);
    let o = go(&mut second, s.path(), true).unwrap_or_else(|e| panic!("{e}"));
    assert!(o.shipped);
    assert_eq!(second.shown("coder").len(), 1, "the question differs: the model is asked");
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn an_attempt_that_failed_on_its_own_is_asked_again() {
    let s = Scratch::new("kept-red");
    let mut engine = script(&[BAD, GOOD]);
    let o = go(&mut engine, s.path(), false).unwrap_or_else(|e| panic!("{e}"));
    assert!(o.shipped);
    assert_eq!(engine.shown("coder").len(), 2, "no machine stopped it: both are asked");
}
