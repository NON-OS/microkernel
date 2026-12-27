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

//! The language of a project is read from the words of its request, and
//! the spec writer is asked for a suite in that language: a shell or a
//! JavaScript suite is judged as a Python one is, and built by forge new.

use agent_forge::agents::Lang;
use agent_forge::cli::read_project;
use agent_forge::forge::{new_project, write_spec, Built};
use agent_forge::purse::HostKeyring;

use crate::project::{config, APPROVE, GOOD, KEY, PLAN, PROMPT, SEALED, TEST};
use crate::scratch::Scratch;
use crate::script::Script;

fn answer(path: &str, test: &str) -> String {
    format!("FILE: SPEC.md\n```\nwhat it does\n```\nFILE: {path}\n```\n{test}```\n")
}

#[test]
fn the_request_names_the_language() {
    let read = [
        ("double a number", Lang::Python),
        ("a Python function slugify(text) that makes a URL slug", Lang::Python),
        ("a shell script src/add.sh that prints the sum", Lang::Shell),
        ("a POSIX sh filter that reverses each line", Lang::Shell),
        ("write src/reverse.sh, which reverses each line", Lang::Shell),
        ("In JavaScript (CommonJS), write src/emitter.js", Lang::Node),
        ("an event emitter for Node.js.", Lang::Node),
        ("a shell sort function in Python", Lang::Python),
        ("a Python script that wraps a shell script", Lang::Python),
        ("a shell script that calls python3 on each file", Lang::Shell),
    ];
    for (prompt, lang) in read {
        assert_eq!(Lang::of(prompt), lang, "{prompt}");
    }
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn a_shell_request_gets_a_shell_suite_judged_like_any_other() {
    let s = Scratch::new("lang-sh");
    let mut engine = Script::default()
        .answer("planner", &answer("tests/sealed/test_add.py", "def test_add():\n    pass\n"))
        .answer("planner", &answer(SEALED, "echo -e '2\\n3' | sh src/add.sh\n"))
        .answer("planner", &answer(SEALED, "if [ 1 = 1 ; then\n"))
        .answer("planner", &answer(SEALED, "true\n"))
        .answer("planner", &answer(SEALED, TEST));
    let mut cfg = config(false);
    cfg.plans = 5;
    write_spec(&mut engine, &cfg, PROMPT, s.path()).unwrap_or_else(|e| panic!("{e}"));
    let asked = engine.shown("planner");
    assert!(asked[0].contains("tests/sealed/test_<name>.sh: a POSIX sh script"), "{}", asked[0]);
    assert!(asked[1].contains("there is no tests/sealed/test_<name>.sh"), "{}", asked[1]);
    assert!(asked[2].contains("line 1: `echo -e` prints the `-e` itself"), "{}", asked[2]);
    assert!(asked[3].contains("test_add.sh does not parse: "), "{}", asked[3]);
    assert!(asked[4].contains("passes with no code at all"), "{}", asked[4]);
    let (_, seals) = read_project(s.path()).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(seals, [(SEALED.to_string(), TEST.to_string())]);
}

#[test]
fn a_javascript_request_gets_a_node_suite() {
    let s = Scratch::new("lang-js");
    let test =
        "const test = require('node:test');\nconst assert = require('node:assert/strict');\n\
        const { double } = require('../../src/double.js');\n\
        test('doubles', () => { assert.equal(double(4), 8); });\n";
    let path = "tests/sealed/test_double.js";
    let mut engine = Script::default().answer("planner", &answer(path, test));
    let prompt = "In JavaScript, write src/double.js exporting double(n)";
    write_spec(&mut engine, &config(false), prompt, s.path()).unwrap_or_else(|e| panic!("{e}"));
    assert!(engine.shown("planner")[0].contains("node:test and node:assert/strict"));
    let (_, seals) = read_project(s.path()).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(seals, [(path.to_string(), test.to_string())]);
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn forge_new_builds_a_shell_script_from_a_shell_request() {
    let s = Scratch::new("lang-new");
    let folder = s.path().join("adder");
    let mut engine = Script::default()
        .answer("planner", &answer(SEALED, TEST))
        .answer("planner", PLAN)
        .answer("coder", GOOD)
        .answer("reviewer", APPROVE);
    let keyring = &mut HostKeyring::default();
    let order = (PROMPT, folder.as_path());
    let built = new_project(&mut engine, keyring, &config(false), order, KEY, &mut |_| true);
    let Ok(Some(Built::Ran { outcome, wrote, .. })) = built else { panic!("{built:?}") };
    assert!(outcome.shipped);
    assert_eq!(wrote, ["src/add.sh"]);
}
