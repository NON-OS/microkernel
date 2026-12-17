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
//! A request handler made with `server=` is named when the report holds
//! the error of that call, and only then: not without it, not on the line
//! that defines the class, a call with no `server=`, a call of another
//! class, or in a file that is no Python.

use agent_forge::forge::{red, Applied};
use agent_forge::tree::Change;

fn told(text: &str, report: &str) -> String {
    told_in(text, report, "src/todoapi/server.py")
}

fn told_in(text: &str, report: &str, path: &str) -> String {
    let change = Change { path: path.into(), before: None, after: Some(text.as_bytes().to_vec()) };
    red(&[change], &Applied::default(), "", report, None)
}

/// What 42-todo-api wrote in attempt five of a tier 5 run, cut down.
const SERVER: &str = "class TodoHandler(BaseHTTPRequestHandler):\n    \
    def __init__(self, *args, server=None, **kwargs):\n        \
    super().__init__(*args, **kwargs)\n\ndef start_server(port=0):\n    \
    server = Store()\n    \
    handler = lambda *args, **kwargs: TodoHandler(*args, server=server, **kwargs)\n    \
    other = Store(server=server)\n    plain = TodoHandler(a, b, c)\n";

/// Its report, cut down to the traceback of the server thread.
const REPORT: &str = "E   http.client.RemoteDisconnected: Remote end closed connection\n\
    Traceback (most recent call last):\n\
    TypeError: BaseRequestHandler.__init__() got multiple values for argument 'server'\n";

#[test]
fn a_handler_made_with_server_is_named_with_the_error() {
    let note = told(SERVER, REPORT);
    let want = "In src/todoapi/server.py, line 7, `handler = lambda *args, **kwargs: \
        TodoHandler(*args, server=server, **kwargs)` hands server to TodoHandler a second \
        time (got multiple values for argument 'server')";
    assert!(note.contains(want), "{note}");
    assert!(note.contains("as ThreadingHTTPServer((\"127.0.0.1\", port), TodoHandler)"));
    assert_eq!(note.matches("a second time").count(), 1, "{note}");
}

#[test]
fn without_the_error_nothing_is_named() {
    let report = REPORT.replace("got multiple values for argument 'server'", "boom");
    assert!(!told(SERVER, &report).contains("a second time"));
    assert!(!told_in(SERVER, REPORT, "src/todoapi/server.txt").contains("a second time"));
}

/// What 48-notes-api wrote in attempt six of a later run, cut down.
const NOTES: &str = "class NotesHandler(BaseHTTPRequestHandler):\n    \
    def __init__(self, server, *args, **kwargs):\n        \
    super().__init__(*args, **kwargs)\n\nclass NotesServer:\n    \
    def start(self, port):\n        \
    handler = lambda *args, **kwargs: NotesHandler(self, *args, **kwargs)\n        \
    plain = NotesHandler(a, b, c)\n        alone = lambda *a: NotesHandler(*a)\n";

/// Its report, cut down to the traceback of the server thread.
const MANY: &str = "    handler = lambda *args, **kwargs: NotesHandler(self, *args, **kwargs)\n\
    TypeError: BaseRequestHandler.__init__() takes 4 positional arguments but 5 were given\n";

#[test]
fn a_handler_made_with_an_argument_before_the_three_is_named() {
    let note = told_in(NOTES, MANY, "src/notes/server.py");
    let want = "In src/notes/server.py, line 7, `handler = lambda *args, **kwargs: \
        NotesHandler(self, *args, **kwargs)` hands self to NotesHandler before the three \
        (BaseRequestHandler.__init__() takes 4 positional arguments but 5 were given)";
    assert!(note.contains(want), "{note}");
    assert_eq!(note.matches("server makes each").count(), 1, "{note}");
    let starred = told_in(&NOTES.replace("self, *args, **", "self,*a, **"), MANY, "src/n.py");
    assert!(starred.contains("hands self to NotesHandler"), "{starred}");
    let keyword = told_in(&NOTES.replace("(self, *args", "(*args, server=self"), MANY, "s.py");
    assert!(!keyword.contains("a second time"), "{keyword}");
    assert!(!told_in(NOTES, "TypeError: boom\n", "s.py").contains("before the three"));
}

/// What 45-message-board wrote in attempt three of a later run, cut down.
const MADE: &str = "class MessageHandler(BaseHTTPRequestHandler):\n    pass\n\n\
    def start_server(port=0):\n    server = MessageHandler()\n    \
    plain = MessageHandler(a, b, c)\n";

#[test]
fn a_handler_made_with_none_of_the_three_is_named() {
    let none = "E   TypeError: BaseRequestHandler.__init__() missing 3 required positional \
        arguments: 'request', 'client_address', and 'server'\n";
    let note = told_in(MADE, none, "src/board/server.py");
    let want = "In src/board/server.py, line 5, `server = MessageHandler()` makes a \
        MessageHandler itself, with none of the three";
    assert!(note.contains(want), "{note}");
    assert_eq!(note.matches("server makes each").count(), 1, "{note}");
    assert!(!told_in(MADE, "E   TypeError: boom\n", "s.py").contains("server makes each"));
}

/// What 43-url-shortener wrote in attempt five of a later run, cut down.
const PASSED: &str = "class ShortenerHandler(SimpleHTTPRequestHandler):\n    \
    def __init__(self, *args, server=None, **kwargs):\n        \
    super().__init__(*args, server=server, **kwargs)\n\nclass Store:\n    \
    def __init__(self, server=None):\n        super().__init__(server=server)\n";

#[test]
fn a_handler_passing_server_on_to_its_base_is_named() {
    let note = told(PASSED, REPORT);
    let want = "In src/todoapi/server.py, line 3, `super().__init__(*args, server=server, \
        **kwargs)` hands server to the __init__ of the base of ShortenerHandler a second time";
    assert!(note.contains(want) && note.contains("Delete the __init__ of ShortenerHandler"));
    assert_eq!(note.matches("of the base of").count(), 1, "{note}");
    let report = REPORT.replace("got multiple values for argument 'server'", "boom");
    assert!(!told(PASSED, &report).contains("of the base of"));
    let plain = PASSED.replace("*args, server=server, **", "*args, **");
    assert!(!told(&plain, REPORT).contains("of the base of"));
}
