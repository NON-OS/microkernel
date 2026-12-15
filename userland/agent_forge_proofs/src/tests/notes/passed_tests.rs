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

//! A server attribute a handler reads that the attempt passes as a keyword
//! to a call bound to a name is told that the set never reaches the
//! server; the same keyword to a server class, a comparison in place of a
//! keyword, or a keyword of another name says no such thing.

use agent_forge::forge::{red, Applied};
use agent_forge::tree::Change;

/// What 42-todo-api wrote in attempt five of a later run, cut down.
const SERVER: &str = "class TodoHandler(BaseHTTPRequestHandler):\n    def do_POST(self):\n        \
    todo = {'id': self.server.next_id}\n\ndef start_server(port=0):\n    \
    server = SimpleNamespace(todos={}, next_id=1)\n    \
    httpd = socketserver.TCPServer((\"\", port), TodoHandler)\n";

/// The traceback of its request thread, as pytest captured it.
const REPORT: &str = "  File \"/tmp/wt/src/todoapi/server.py\", line 3, in do_POST\n    \
    todo = {'id': self.server.next_id}\n\
    AttributeError: 'TCPServer' object has no attribute 'next_id'\n";

fn told(text: &str) -> String {
    let after = Some(text.as_bytes().to_vec());
    red(
        &[Change { path: "src/todoapi/server.py".into(), before: None, after }],
        &Applied::default(),
        "",
        REPORT,
        None,
    )
}

#[test]
fn a_keyword_of_a_call_bound_to_a_name_is_told_it_never_reaches_the_server() {
    let said = "src/todoapi/server.py, line 3, reads `todo = {'id': self.server.next_id}`, and \
                the attempt passes next_id= to SimpleNamespace as server, and server is not \
                the server socketserver made, which self.server is. Set httpd.next_id = ... \
                on what the server call returns, once it is made, before it serves.";
    assert!(told(SERVER).contains(said), "{}", told(SERVER));
    let first = told(&SERVER.replace("(todos={}, next_id=1)", "(next_id=1)"));
    assert!(first.contains("passes next_id= to SimpleNamespace"), "{first}");
}

#[test]
fn a_server_call_a_comparison_or_another_keyword_is_not_such_a_set() {
    let none = "no line the attempt wrote sets next_id";
    for text in [
        SERVER.replace("SimpleNamespace(", "MyServer("),
        SERVER.replace("next_id=1", "next_id==1"),
        SERVER.replace("next_id=1", "last_next_id=1"),
        SERVER.replace("server = SimpleNamespace", "server.x = SimpleNamespace"),
        SERVER.replace("server = SimpleNamespace", "x = a b.SimpleNamespace"),
    ] {
        assert!(told(&text).contains(none), "{text}");
    }
}
