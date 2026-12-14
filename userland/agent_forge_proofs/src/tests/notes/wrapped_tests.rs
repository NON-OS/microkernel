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
//! A server attribute a handler reads that the attempt sets on `self` in
//! a wrapper class of its own, or on a name bound to the class of the
//! handler, is told that the set never reaches the server; a set on a
//! server class, or on the server itself, says nothing.

use agent_forge::forge::{red, Applied};
use agent_forge::tree::Change;

/// What 48-notes-api wrote in attempt six, cut to the lines that matter.
const SERVER: &str = "class H:\n    def do_POST(self):\n        \
    note = {'id': self.server.next_id}\n\nclass NotesServer:\n    \
    def __init__(self):\n        self.notes = {}\n        self.next_id = 1\n";

/// The traceback of its request thread, as pytest captured it.
const REPORT: &str = "  File \"/tmp/wt/src/notes/server.py\", line 3, in do_POST\n    \
    note = {'id': self.server.next_id}\n\
    AttributeError: 'TCPServer' object has no attribute 'next_id'\n";

fn told(text: &str) -> String {
    let change =
        Change { path: "src/notes/server.py".into(), before: None, after: Some(text.into()) };
    red(&[change], &Applied::default(), "", REPORT, None)
}

#[test]
fn a_set_on_a_wrapper_class_is_told_it_never_reaches_the_server() {
    let said = "src/notes/server.py, line 3, reads `note = {'id': self.server.next_id}`, and the \
                attempt sets self.next_id on NotesServer, a class of its own, not on the \
                server, and self.server in a handler is the server socketserver made. Set \
                server.next_id = ... once where the server is made, before it serves.";
    assert!(told(SERVER).contains(said), "{}", told(SERVER));
    let based = SERVER.replace("class NotesServer:", "class NotesServer(Base):");
    assert!(told(&based).contains("sets self.next_id on NotesServer, a class"), "a base");
}

#[test]
fn a_set_on_a_server_class_or_on_the_server_says_nothing() {
    let served = SERVER.replace("class NotesServer:", "class NotesServer(HTTPServer):");
    let on_server = SERVER.replace("self.next_id = 1", "server.next_id = 1");
    let other = SERVER.replace("self.next_id = 1", "self.next_ids = 1");
    for text in [served, on_server] {
        assert!(!told(&text).contains("reads `note"), "{text}");
    }
    assert!(told(&other).contains("no line the attempt wrote sets next_id"), "{other}");
}

/// What 45-message-board wrote in attempt four, cut down: the handler class
/// bound to the name server, and the store set on it.
const ALIAS: &str = "class MessageHandler(http.server.BaseHTTPRequestHandler):\n    \
    def do_GET(self):\n        rows = [m for m in self.server.messages]\n\n\
    def start_server(port=0):\n    server = MessageHandler\n    server.messages = []\n    \
    httpd = socketserver.TCPServer((\"\", port), server)\n";

#[test]
fn a_set_on_a_name_bound_to_the_handler_class_is_told_it_never_reaches_the_server() {
    let report = "  File \"/tmp/wt/src/board/server.py\", line 3, in do_GET\n    \
        rows = [m for m in self.server.messages]\n\
        AttributeError: 'TCPServer' object has no attribute 'messages'\n";
    let file = |t: &str| Change {
        path: "src/board/server.py".into(),
        before: None,
        after: Some(t.as_bytes().to_vec()),
    };
    let told = |c: Change| red(&[c], &Applied::default(), "", report, None);
    let change = file(ALIAS);
    let said = "src/board/server.py, line 3, reads `rows = [m for m in self.server.messages]`, \
        and the attempt sets server.messages, and server is MessageHandler, the class of the \
        handler, not the server socketserver made, which self.server is. Set httpd.messages \
        = ... on what the server call returns, once it is made, before it serves.";
    assert!(told(change.clone()).contains(said), "{}", told(change));
    let served = ALIAS.replace("(http.server.BaseHTTPRequestHandler)", "(HTTPServer)");
    let made = ALIAS.replace("server = MessageHandler", "server = made()");
    for text in [served, made] {
        assert!(!told(file(&text)).contains("reads `rows"), "{text}");
    }
}
