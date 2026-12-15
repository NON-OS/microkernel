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

/// What 46-counter-service wrote in attempt five of a run, cut down: the
/// index it read one place off, and a later method that reads no split.
const COUNTER: &str = "class CounterHandler(BaseHTTPRequestHandler):\n    \
    def do_POST(self):\n        path_parts = self.path.split('/')\n        \
    if len(path_parts) != 4 or path_parts[2] != 'incr':\n            return\n        \
    name = path_parts[3]\n        last = path_parts[-1] + path_parts[7] + path_parts[3]\n    \
    def do_GET(self):\n        other = path_parts[5]\n";

/// Its report, cut down: the route answered 404.
const COUNTED: &str = "tests/sealed/test_counter_service.py::test_incr_default_and_by_raw FAILED\n\
    >       assert raw(port, \"POST\", \"/counters/hits/incr\") == (200, {\"value\": 1})\n\
    E       b'<p>Error code: 404</p>'\n";

#[test]
fn each_index_the_function_reads_is_named_with_what_it_holds() {
    let note = told(COUNTER, COUNTED);
    let want = "There path_parts[2] is 'hits', path_parts[3] is 'incr', \
        path_parts[-1] is 'incr', path_parts[7] is past its end. So `path_parts[2] != 'incr'` \
        is True, as 'incr' is path_parts[3], `len(path_parts) != 4` is False. Read each index";
    assert!(note.contains(want), "{note}");
    assert!(!note.contains("path_parts[5] is"), "an index of another method: {note}");
}

#[test]
fn an_index_of_another_name_is_not_read_as_one_of_the_list() {
    let text = COUNTER.replace("path_parts = self", "parts = self");
    let note = told(&text, COUNTED);
    assert!(note.contains("names start at index 1. Read each index"), "{note}");
    assert!(!note.contains("There path"), "{note}");
    assert!(!note.contains("There parts"), "{note}");
    let unnamed = COUNTER.replace("path_parts = self.path", "if self.path");
    assert!(!told(&unnamed, COUNTED).contains("There path"));
}

#[test]
fn only_the_bound_name_itself_is_read_by_index() {
    let text = "class H(BaseHTTPRequestHandler):\n    def do_POST(self):\n        \
        parts = self.path.split('/')\n        a = xparts[2] + self.parts[3] + _parts[0] + parts[1]\n";
    let note = told(text, COUNTED);
    assert!(note.contains("There parts[1] is 'counters'. Read"), "{note}");
    let dotted = "class H(BaseHTTPRequestHandler):\n    def do_POST(self):\n        \
        self.parts = self.path.split('/')\n        a = self.parts[2]\n";
    assert!(!told(dotted, COUNTED).contains("There self"), "{}", told(dotted, COUNTED));
}

/// What 41-kv-store wrote in the last attempt of a later run, cut down,
/// and its report: GET /kv answered 404.
const KV: &str = "class KVHandler(BaseHTTPRequestHandler):\n    def do_GET(self):\n        \
    key = self.path.split('/')[-1]\n        if key == '':\n            return\n";
const LISTED: &str =
    ">       assert raw(srv, \"GET\", \"/kv\") == (200, {\"keys\": [\"a\", \"b\"]})\n\
    E       AssertionError: assert (404, {'error': 'not found'}) == (200, {'keys': ['a', 'b']})\n";

#[test]
fn a_path_of_one_name_and_an_index_off_the_split_are_named() {
    let note = told(KV, LISTED);
    let want = "line 3, `key = self.path.split('/')[-1]`: for the /kv the test asked for, the \
        split gives ['', 'kv'], so index 0 is the empty string before the first '/' and the \
        names start at index 1. There split('/')[-1] is 'kv'. Read";
    assert!(note.contains(want), "{note}");
    let far = told(&KV.replace("[-1]", "[1][0] + x.split('/')[9]"), LISTED);
    assert!(far.contains("There split('/')[1] is 'kv', split('/')[9] is past its end."), "{far}");
    assert!(told(&KV.replace("[-1]", "[i]"), LISTED).contains("index 1. Read"));
    let bare = told(&KV.replace("key = ", "").replace("return\n", "return {}[0]\n"), LISTED);
    assert!(bare.contains("There split('/')[-1] is 'kv'.") && !bare.contains("[0] is"), "{bare}");
}
