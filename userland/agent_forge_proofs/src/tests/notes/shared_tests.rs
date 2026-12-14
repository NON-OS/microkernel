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
//! A request handler that keeps its data in its class body is told that
//! every server shares it when the failed assertion holds a value the
//! failed test never wrote; data in a method, in a class that handles no
//! requests, a setting that is no store, a report whose values all come
//! from the test and a file that is no Python say nothing.

use agent_forge::forge::{red, Applied};
use agent_forge::tree::Change;

fn file(path: &str, text: &str) -> Change {
    Change { path: path.into(), before: None, after: Some(text.as_bytes().to_vec()) }
}

fn told(path: &str, text: &str, report: &str) -> String {
    red(&[file(path, text)], &Applied::default(), "", report, None)
}

/// What 42-todo-api wrote in attempt four of a later run, cut down.
const SERVER: &str = "import http.server\n\n\
    class TodoHandler(http.server.BaseHTTPRequestHandler):\n    todos = {}\n    next_id = 1\n\
    \n    def do_POST(self):\n        TodoHandler.todos[TodoHandler.next_id] = {}\n";

/// Its report, cut down: the title of an earlier test came back.
const REPORT: &str = "______ test_patch_and_delete_raw ______\n\
    base = ('http://127.0.0.1:45461', 45461)\n\
        def test_patch_and_delete_raw(base):\n            _, port = base\n\
            raw(port, \"POST\", \"/todos\", {\"title\": \"a\"})\n\
    >       assert raw(port, \"PATCH\", \"/todos/1\", {\"done\": True}) == (200, {\"id\": 1, \
    \"title\": \"a\", \"done\": True})\n\
    E       AssertionError: assert (200, {'id': 1, 'title': 'milk', 'done': True}) == \
    (200, {'id': 1, 'title': 'a', 'done': True})\n";

const NOTE: &str = "In src/todoapi/server.py, line 4: TodoHandler keeps todos and next_id in \
    its class body";

#[test]
fn a_store_in_the_class_of_a_handler_is_named_with_the_value_from_elsewhere() {
    let note = told("src/todoapi/server.py", SERVER, REPORT);
    assert!(note.contains(NOTE) && note.contains("('milk', which the failed test"), "{note}");
    assert!(note.contains("set server.todos = ...") && note.contains("self.server.todos"));
    assert_eq!(note.matches("in its class body").count(), 1, "{note}");
    let typed = SERVER.replace("todos = {}", "todos: dict = {}");
    assert!(told("src/todoapi/server.py", &typed, REPORT).contains(NOTE), "a typed name");
}

#[test]
fn what_is_not_such_a_store_or_such_a_failure_says_nothing() {
    let quiet = |path: &str, text: &str, report: &str| {
        let note = told(path, text, report);
        assert!(!note.contains("in its class body"), "{path} {text} {report}: {note}");
    };
    let own = REPORT.replace("'milk'", "'a'");
    quiet("src/todoapi/server.py", SERVER, &own);
    quiet("src/todoapi/server.js", SERVER, REPORT);
    quiet("src/todoapi/server.py", &SERVER.replace("RequestHandler", "Base"), REPORT);
    let settings = SERVER.replace("todos = {}", "kind = 'x'").replace("next_id = 1", "on = True");
    quiet("src/todoapi/server.py", &settings, REPORT);
    let in_method = SERVER.replace("    todos = {}\n    next_id = 1\n", "")
        + "        todos = {}\n        next_id = 1\n";
    quiet("src/todoapi/server.py", &in_method, REPORT);
    quiet("src/todoapi/server.py", SERVER, "no error\n");
    let slots = SERVER.replace("todos = {}", "__slots__ = []").replace("next_id = 1", "");
    quiet("src/todoapi/server.py", &slots, REPORT);
    let plain = SERVER.replace("    todos = {}\n    next_id = 1\n", "")
        + "\nclass Store:\n    todos = {}\n";
    quiet("src/todoapi/server.py", &plain, REPORT);
}
