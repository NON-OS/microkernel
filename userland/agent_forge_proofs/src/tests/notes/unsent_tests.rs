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

//! A test that saw the connection closed with no answer names each status
//! a do_ method sends with no end to its headers; one with end_headers
//! after it, one in a helper, one in a test file, and any report without
//! the closed connection say nothing.

use agent_forge::forge::{red, Applied};
use agent_forge::tree::Change;

fn file(path: &str, text: &str) -> Change {
    Change { path: path.into(), before: None, after: Some(text.as_bytes().to_vec()) }
}

/// What 42-todo-api wrote in attempt six of a run, cut down.
const TODO: &str = "class TodoHandler(BaseHTTPRequestHandler):\n    \
    def do_DELETE(self):\n        if self.path.startswith('/todos/'):\n            \
    if found:\n                self.send_response(204)\n            else:\n                \
    self.send_response(404)\n                self.end_headers()\n\n    \
    def _status(self, code):\n        self.send_response(code)\n";

/// The end of what the test said.
const CLOSED: &str = "E           http.client.RemoteDisconnected: Remote end closed connection \
                      without response\n";

fn told(text: &str, path: &str, report: &str) -> String {
    red(&[file(path, text)], &Applied::default(), "", report, None)
}

#[test]
fn a_status_sent_with_no_end_to_its_headers_is_named() {
    let said = told(TODO, "src/todoapi/server.py", CLOSED);
    let want = "In src/todoapi/server.py, line 5: `self.send_response(204)` in do_DELETE has \
                no self.end_headers() after it";
    assert!(said.contains(want), "{said}");
    assert_eq!(said.matches("has no self.end_headers()").count(), 1, "{said}");
    // The end of the headers deeper in the block counts.
    let deeper = TODO.replace(
        "                self.send_response(204)\n",
        "                self.send_response(204)\n                if x:\n                    \
         self.end_headers()\n",
    );
    assert!(!told(&deeper, "s.py", CLOSED).contains("has no self.end_headers()"));
    // A blank line inside the block does not end it.
    let spaced = "class H(BaseHTTPRequestHandler):\n    def do_GET(self):\n        \
                  self.send_response(200)\n\n        self.end_headers()\n";
    assert!(!told(spaced, "s.py", CLOSED).contains("has no self.end_headers()"));
    // A function defined inside the method is not the method.
    let inner = "class H(BaseHTTPRequestHandler):\n    def do_GET(self):\n        \
                 def body():\n            return 1\n        self.send_response(200)\n";
    assert!(told(inner, "s.py", CLOSED).contains("line 5: `self.send_response(200)` in do_GET"));
}

#[test]
fn an_end_of_headers_after_the_if_that_picks_the_status_counts() {
    // 43-url-shortener, attempt five: the status picked in an if and an
    // else, the headers ended once after both.
    let picked = "class H(BaseHTTPRequestHandler):\n    def do_POST(self):\n        try:\n            \
                  if same:\n                self.send_response(200)\n            else:\n                \
                  self.send_response(201)\n            self.end_headers()\n        except E:\n            \
                  self.send_response(400)\n            self.end_headers()\n";
    assert!(!told(picked, "s.py", CLOSED).contains("has no self.end_headers()"));
    // A return before the end of the headers leaves them unsent.
    let gone = picked
        .replace("self.send_response(200)\n", "self.send_response(200)\n                return\n");
    assert!(told(&gone, "s.py", CLOSED).contains("line 5: `self.send_response(200)` in do_POST"));
    let valued = gone.replace("return\n", "return None\n");
    assert!(told(&valued, "s.py", CLOSED).contains("line 5: `self.send_response(200)` in do_POST"));
    // An elif, and the end of the headers in an if after the else.
    let elif = picked.replace("else:", "elif other:");
    assert!(!told(&elif, "s.py", CLOSED).contains("line 5: `self.send_response(200)`"));
    let later = picked.replace(
        "            self.end_headers()\n        except",
        "            if h:\n                self.end_headers()\n        except",
    );
    assert!(!told(&later, "s.py", CLOSED).contains("line 5: `self.send_response(200)`"));
    // A handler of the try never runs after its body.
    let handled =
        picked.replace("            self.end_headers()\n        except", "        except");
    assert!(told(&handled, "s.py", CLOSED).contains("line 7: `self.send_response(201)` in do_POST"));
    // The end of the headers in the elif runs only when it is taken.
    let branch = handled
        .replace("else:", "elif other:")
        .replace("(201)\n", "(201)\n                self.end_headers()\n");
    assert!(told(&branch, "s.py", CLOSED).contains("line 5: `self.send_response(200)`"));
    // An else later in the same block may run after it.
    let after = "class H(BaseHTTPRequestHandler):\n    def do_GET(self):\n        \
                 self.send_response(200)\n        if h:\n            pass\n        else:\n            \
                 self.end_headers()\n";
    assert!(!told(after, "s.py", CLOSED).contains("has no self.end_headers()"));
    // The next method is not run after it.
    let next = handled.replace(
        "        except E:",
        "    def do_GET(self):\n        self.end_headers()\n        except E:",
    );
    assert!(told(&next, "s.py", CLOSED).contains("line 7: `self.send_response(201)`"));
    // A finally runs after it.
    let last = handled.replace(
        "        except E:",
        "        finally:\n            self.end_headers()\n        except E:",
    );
    assert!(!told(&last, "s.py", CLOSED).contains("line 7: `self.send_response(201)`"));
}

#[test]
fn a_report_with_no_closed_connection_and_a_test_file_say_nothing() {
    let failed = "E       assert 500 == 204\n";
    assert!(!told(TODO, "src/todoapi/server.py", failed).contains("has no self.end_headers()"));
    assert!(!told(TODO, "tests/test_server.py", CLOSED).contains("has no self.end_headers()"));
    assert!(!told(TODO, "src/todoapi/server.txt", CLOSED).contains("has no self.end_headers()"));
}
