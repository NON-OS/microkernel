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

//! A failed JavaScript test is told with the line of the sealed test that
//! raised it, and without the frames of the runtime; a line inside a test
//! with the lines of the test that lead to it. Nothing is added for the
//! place a test starts, a Python or a shell test, or a line the test does
//! not have.

use agent_forge::check::quiet;
use agent_forge::forge::{new_project, raised, Built};
use agent_forge::purse::HostKeyring;

use crate::project::{config, APPROVE, KEY};
use crate::scratch::Scratch;
use crate::script::Script;

const PATH: &str = "tests/sealed/test_double.js";
const TEST: &str = "const assert = require('node:assert/strict');\n\
const { double } = require('../../src/double.js');\n\n\
assert.equal(double(4), 8);\nassert.equal(double(0), 0);\n";
const REPORT: &str = "# AssertionError [ERR_ASSERTION]: 12 == 8\n\
#     at Object.<anonymous> (/tmp/wt/tests/sealed/test_double.js:4:8)\n\
#     at Module._compile (node:internal/modules/cjs/loader:1781:14)\n\
#     at node:internal/main/run_main_module:36:49 {\n\
#   code: 'ERR_ASSERTION',\n\
  location: '/tmp/wt/tests/sealed/test_double.js:1:1'\n";
const HEAD: &str = "\nThe lines of the sealed test that failed:\n";

fn sealed(path: &str) -> Vec<(String, String)> {
    vec![(path.to_string(), TEST.to_string())]
}

#[test]
fn the_line_a_frame_names_is_quoted_once() {
    let twice = format!("{REPORT}{REPORT}");
    let told = raised(&sealed(PATH), &twice);
    assert_eq!(told, format!("{HEAD}{PATH} line 4: assert.equal(double(4), 8);\n"));
}

#[test]
fn nothing_is_added_where_no_line_of_the_test_is_named() {
    let start = "  location: '/tmp/wt/tests/sealed/test_double.js:5:1'\n";
    assert_eq!(raised(&sealed(PATH), start), "", "where a test starts");
    let python = REPORT.replace(".js", ".py");
    assert_eq!(raised(&sealed("tests/sealed/test_double.py"), &python), "", "pytest quotes it");
    let beyond = REPORT.replace(".js:4:8", ".js:40:8");
    assert_eq!(raised(&sealed(PATH), &beyond), "", "a line the test does not have");
    assert_eq!(raised(&sealed(PATH), &REPORT.replace(".js:4:8", ".js:3:8")), "", "a blank line");
    assert_eq!(raised(&sealed("tests/sealed/other.js"), REPORT), "", "another file");
}

#[test]
fn the_frames_of_the_runtime_are_taken_out_and_the_rest_is_kept() {
    let kept = quiet(REPORT);
    assert!(!kept.contains("node:internal"), "{kept}");
    assert_eq!(kept.lines().count(), REPORT.lines().count() - 2);
    assert!(kept.contains("at Object.<anonymous> (/tmp/wt/tests/sealed/test_double.js:4:8)"));
    assert_eq!(quiet("at ease\nnode:internal/ is a word\n"), "at ease\nnode:internal/ is a word\n");
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn a_coder_whose_javascript_failed_is_shown_the_line_and_no_runtime_frame() {
    let s = Scratch::new("raised");
    let folder = s.path().join("double");
    let file = |path: &str, text: &str| format!("FILE: {path}\n```\n{text}```\n");
    let spec = format!("{}{}", file("SPEC.md", "double(n) is 2 * n\n"), file(PATH, TEST));
    let plan = format!("task double the module\nwrites double src\nproves double {PATH}\n");
    let code = |k: u8| file("src/double.js", &format!("exports.double = (n) => {k} * n;\n"));
    let mut engine = Script::default().answer("planner", &spec).answer("planner", &plan);
    engine = engine.answer("coder", &code(3)).answer("coder", &code(2));
    engine = engine.answer("reviewer", APPROVE);
    let order = ("In JavaScript, write src/double.js exporting double(n)", folder.as_path());
    let keyring = &mut HostKeyring::default();
    let built = new_project(&mut engine, keyring, &config(false), order, KEY, &mut |_| true);
    assert!(matches!(built, Ok(Some(Built::Ran { ref outcome, .. })) if outcome.shipped));
    let told = &engine.shown("coder")[1];
    assert!(told.contains(&format!("{HEAD}{PATH} line 4: assert.equal(double(4), 8);\n")));
    assert!(told.contains("12 !== 8") && !told.contains("node:internal"), "{told}");
}

#[test]
fn a_line_inside_a_test_is_told_with_the_lines_that_lead_to_it() {
    let test = [
        "const test = require('node:test');",
        "test('first', () => {",
        "  assert.equal(1, 1);",
        "});",
        "test('off', () => {",
        "  const unsub = e.on('a', f);",
        "  e.on('a', f);",
        "  unsub();",
        "  assert.equal(e.listenerCount('a'), 1);",
        "});",
        "assert.equal(top, 1);",
    ];
    let sealed = [(PATH.to_string(), test.join("\n"))];
    let at = |n: usize| REPORT.replace(".js:4:8", &format!(".js:{n}:8"));
    let lines: Vec<String> = (5..=9).map(|n| format!("  {n}: {}", test[n - 1])).collect();
    let want = format!("line 9: {}\n  in its test:\n{}", test[8].trim(), lines.join("\n"));
    assert_eq!(raised(&sealed, &at(9)), format!("{HEAD}{PATH} {want}\n"));
    let it = test.join("\n").replace("test('off'", "it('off'");
    let told = raised(&[(PATH.to_string(), it)], &at(9));
    assert!(told.contains("  in its test:\n  5: it('off', () => {"), "a test opened by it( {told}");
    let top = raised(&sealed, &at(11));
    assert_eq!(top, format!("{HEAD}{PATH} line 11: assert.equal(top, 1);\n"), "in no test");
    let far = format!("test('far', () => {{\n{}  assert.ok(x);\n}});\n", "  step();\n".repeat(15));
    let told = raised(&[(PATH.to_string(), far)], &at(17));
    assert_eq!(told, format!("{HEAD}{PATH} line 17: assert.ok(x);\n"), "opened too far above");
}
