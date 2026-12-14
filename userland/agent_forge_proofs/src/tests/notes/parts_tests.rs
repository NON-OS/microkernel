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
//! A path split by '/' is shown the parts of the path a test asked for
//! only when an error line of the report holds a 404, not when a test
//! that passed has 404 in its name.

use agent_forge::forge::{red, Applied};
use agent_forge::tree::Change;

fn file(path: &str, text: &str) -> Change {
    Change { path: path.into(), before: None, after: Some(text.as_bytes().to_vec()) }
}

fn told(text: &str, report: &str) -> String {
    red(&[file("src/todoapi/server.py", text)], &Applied::default(), "", report, None)
}

/// What 42-todo-api wrote in attempt four of a later run, cut down.
const SERVER: &str =
    "class TodoHandler(BaseHTTPRequestHandler):\n    def do_PATCH(self):\n        \
    parts = self.path.split('/')\n        todo_id = int(parts[-1])\n";

/// Its report, cut down: a 404 in the name of a test that passed, and a
/// failure that is a title from an earlier test.
const REPORT: &str = "tests/sealed/test_todo_api.py::test_validation_and_404_raw PASSED\n\
    tests/sealed/test_todo_api.py::test_patch_and_delete_raw FAILED\n\
    >       assert raw(port, \"PATCH\", \"/todos/1\", {\"done\": True}) == (200, {\"id\": 1})\n\
    E       AssertionError: assert (200, {'id': 1, 'title': 'milk'}) == (200, {'id': 1})\n";

#[test]
fn a_404_only_in_the_name_of_a_passed_test_says_nothing() {
    assert!(!told(SERVER, REPORT).contains("the split gives"), "{}", told(SERVER, REPORT));
}

#[test]
fn a_404_in_an_error_line_still_names_the_split() {
    let got = REPORT.replace("(200, {'id': 1, 'title': 'milk'})", "(404, {})");
    let note = told(SERVER, &got);
    assert!(note.contains("line 3, `parts = self.path.split('/')`: for the /todos/1"), "{note}");
    let quoted = REPORT.replace("E       AssertionError", "        AssertionError 404");
    assert!(!told(SERVER, &quoted).contains("the split gives"), "a 404 off an error line");
}
