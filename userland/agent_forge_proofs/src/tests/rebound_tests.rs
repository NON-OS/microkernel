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
//! A value a request handler class binds in its body and a method sets
//! through self is named to the next attempt, once a class, and told to
//! live on the server, never on the class every server shares; a change
//! through the class, a name the class does not bind, a container changed
//! in place and a class that handles no request say nothing.

use agent_forge::forge::{rebound, red, Applied};
use agent_forge::tree::Change;

fn file(path: &str, text: &str) -> Change {
    Change { path: path.into(), before: None, after: Some(text.as_bytes().to_vec()) }
}

/// What 42-todo-api wrote in attempt four, cut to the class, and a class
/// after it that handles no request.
const LISTED: &str = "class TodoHandler(http.server.BaseHTTPRequestHandler):\n    \
    todos = {}\n# ids\n    next_id = 1\n\n    def do_POST(self):\n        \
    todo = {'id': self.next_id}\n        self.todos[self.next_id] = todo\n        \
    self.next_id += 1\n        self.next_id = self.next_id + 1\n\
    class Plain:\n    next_id = 1\n    def bump(self):\n        self.next_id += 1\n";

#[test]
fn a_class_value_set_through_self_in_a_handler_is_named_once() {
    let note = rebound(&[file("src/todoapi/server.py", LISTED)]);
    assert_eq!(
        note,
        "\nIn src/todoapi/server.py, line 9: self.next_id sets next_id on the \
         TodoHandler of one request, which the server makes for that request alone, and \
         TodoHandler.next_id keeps its first value, so the next request starts from it \
         again. Keep next_id on the server instead: set server.next_id = ... where the \
         server is made, and change self.server.next_id in place of self.next_id.\n"
    );
    let told = red(&[file("src/todoapi/server.py", LISTED)], &Applied::default(), "", "", None);
    assert!(told.ends_with(&note), "the next attempt is told it: {told}");
    let plain = LISTED.replace("        self.next_id += 1\n", "");
    assert!(rebound(&[file("src/a.py", &plain)]).contains("line 9: self.next_id"), "with =");
    let down = LISTED.replace("        self.next_id = self.next_id + 1\n", "").replace("+=", "-=");
    assert!(rebound(&[file("src/a.py", &down)]).contains("line 9: self.next_id"), "with -=");
    let typed = LISTED.replace("    next_id = 1\n\n", "    next_id: int = 1\n\n");
    assert!(rebound(&[file("src/a.py", &typed)]).contains("line 9: self.next_id"), "typed");
}

#[test]
fn a_change_through_the_class_or_of_an_unbound_name_says_nothing() {
    let class = "class H(BaseHTTPRequestHandler):\n    next_id = 1\n    todos = {}\n    \
                 def do_POST(self):\n        H.next_id += 1\n        self.todos['a'] = 1\n        \
                 self.other = 2\n        self.next_ids = 3\n";
    assert_eq!(rebound(&[file("src/a.py", class)]), "");
    let before = "class H(BaseHTTPRequestHandler):\n    next_id = 1\nclass Plain:\n    \
                  next_id = 1\n    def bump(self):\n        self.next_id += 1\n";
    assert_eq!(rebound(&[file("src/a.py", before)]), "", "a class after the handler");
    assert_eq!(rebound(&[file("src/a.js", LISTED)]), "", "not Python");
    let gone = Change { path: "src/a.py".into(), before: Some(b"x".to_vec()), after: None };
    assert_eq!(rebound(&[gone]), "", "taken away");
}
