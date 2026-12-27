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
//! A project written from a prompt: the suite of the planner is taken only when it
//! parses and fails with no code; a refused suite goes back with its reason;
//! the project written is one the forge reads, sealed by the root it printed.

use std::fs;

use agent_forge::cli::{read_project, seal_root_of};
use agent_forge::forge::write_spec;
use agent_graph::hash::hex;

use crate::project::config;
use crate::scratch::Scratch;
use crate::script::Script;

const SPEC: &str = "FILE: SPEC.md\n```\nsrc/double.py: double(n) returns 2 * n.\n```\n";
const ASKS: &str = "from double import double\n\ndef test_double():\n    assert double(4) == 8\n";
const EMPTY: &str = "def test_nothing():\n    assert True\n";
const BROKEN: &str = "def test_double(:\n    pass\n";

fn answer(test: &str) -> String {
    format!("{SPEC}FILE: tests/sealed/test_double.py\n```\n{test}```\n")
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn a_suite_that_asks_for_nothing_goes_back_and_a_real_one_is_written() {
    let s = Scratch::new("spec");
    let mut engine = Script::default()
        .answer("planner", &answer(BROKEN))
        .answer("planner", &answer(EMPTY))
        .answer("planner", &answer(ASKS));
    let out = write_spec(&mut engine, &config(false), "double a number\n", s.path())
        .unwrap_or_else(|e| panic!("{e}"));
    let asked = engine.shown("planner");
    assert_eq!(asked.len(), 3);
    assert!(asked[1].contains("test_double.py does not parse: "), "{}", asked[1]);
    assert!(asked[2].contains("passes with no code at all"), "{}", asked[2]);
    let (prompt, seals) = read_project(s.path()).unwrap_or_else(|e| panic!("{e}"));
    assert!(prompt.starts_with("double a number\n\nsrc/double.py"), "{prompt}");
    assert_eq!(seals, [("tests/sealed/test_double.py".to_string(), ASKS.to_string())]);
    let root = String::from_utf8_lossy(&hex(&seal_root_of(&seals))).into_owned();
    assert!(out.ends_with(&format!("root    {root}\n")), "{out}");
}

#[test]
fn no_suite_is_written_when_every_try_is_refused() {
    let s = Scratch::new("spec-none");
    let mut engine = Script::default().answer("planner", "FILE: SPEC.md\n```\nsomething\n```\n");
    let err = write_spec(&mut engine, &config(false), "double a number", s.path())
        .err()
        .unwrap_or_else(|| panic!("a suite was taken"));
    assert!(err.contains("there is no tests/sealed/test_<name>.py"), "{err}");
    assert_eq!(engine.shown("planner").len(), config(false).plans as usize);
    assert!(!s.path().join("PROMPT").exists() && !s.path().join("tests").exists());
    assert!(fs::read_dir(s.path().join(".forge")).is_ok());
}
