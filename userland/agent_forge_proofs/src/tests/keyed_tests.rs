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

//! A dict built by a written Python file with keys the test reads as
//! attributes is named with its line and an object asked for; a dict
//! without those keys, a file that is not Python and a report that names
//! no dict say nothing. A query split by hand on a line a traceback runs
//! through is told to parse it with the standard library. A path split by
//! '/' is shown the parts of the path a test asked for when it got a 404.

use agent_forge::forge::{red, Applied};
use agent_forge::tree::Change;

fn file(path: &str, text: &str) -> Change {
    Change { path: path.into(), before: None, after: Some(text.as_bytes().to_vec()) }
}

fn told(changes: &[Change], report: &str) -> String {
    red(changes, &Applied::default(), "", report, None)
}

/// What 42-todo-api wrote in its first attempt, cut short.
const SERVER: &str = "import socketserver\n\ndef start_server(port=0):\n    \
                      server = socketserver.TCPServer((\"\", port), None)\n    \
                      return {'port': port, 'stop': server.shutdown}\n";

/// The errors its sealed test met, in the order pytest gave them.
const SAID: &str = "E   AttributeError: 'dict' object has no attribute 'port'\n\
                    E   AttributeError: 'dict' object has no attribute 'stop'\n\
                    ERROR tests/sealed/test_todo_api.py::test_create_and_list_raw - \
                    AttributeError: 'dict' object has no attribute 'stop'\n";

const NOTE: &str = "The test reads .port and .stop as attributes, and src/todoapi/server.py, \
                    line 5, gives it a dict with those keys: `return {'port': port, 'stop': \
                    server.shutdown}`. A dict has keys, not attributes: give an object that has \
                    them, such as types.SimpleNamespace(port=..., stop=...).";

#[test]
fn a_dict_read_as_an_object_is_named_with_its_line() {
    let said = told(&[file("src/todoapi/server.py", SERVER)], SAID);
    assert_eq!(said.matches(NOTE).count(), 1, "{said}");
    let quoted = "def start():\n    return {\"port\": 1}\n";
    let said = told(&[file("src/app.py", quoted)], SAID);
    let note = "The test reads .port as attributes, and src/app.py, line 2, gives it a dict";
    assert!(said.contains(note), "a key in double quotes is a key: {said}");
}

#[test]
fn a_dict_without_the_keys_or_a_report_without_a_dict_says_nothing() {
    let other = "def start(cfg):\n    print(cfg['port'])\n    \
                 return {'host': 'h', 'stop_at': 3, port: 1}\n";
    let note = "gives it a dict";
    assert!(!told(&[file("src/app.py", other)], SAID).contains(note));
    assert!(!told(&[file("src/notes.txt", SERVER)], SAID).contains(note));
    let plain = "E   AttributeError: 'Server' object has no attribute 'port'\n";
    assert!(!told(&[file("src/todoapi/server.py", SERVER)], plain).contains(note));
}

/// What 45-message-board wrote in attempt six of a later run, cut to the parse.
const QUERY: &str = "    def do_GET(self):\n        q = self.path.split('?', 1)[1]\n        \
    p = dict(x.split('=', 1) for x in q.split('&'))\n        b = q.split(\"&\")\n";

#[test]
fn a_query_split_by_hand_where_a_test_failed_is_told_to_parse_it() {
    let at = |n: u8| format!("  File \"/tmp/wt/src/board/server.py\", line {n}, in do_GET\n");
    let note = told(&[file("src/board/server.py", QUERY)], &at(3));
    assert!(
        note.contains(
            "In src/board/server.py, line 3, `p = dict(x.split('=', 1) for x in \
        q.split('&'))` parses the query by hand"
        ),
        "{note}"
    );
    assert!(note.contains("urllib.parse.parse_qs(url.query)"), "{note}");
    assert!(told(&[file("src/board/server.py", QUERY)], &at(4)).contains("line 4, `b = q.split"));
    for (p, n) in
        [("src/board/server.py", 2), ("src/board/server.py", 33), ("src/board/server.js", 3)]
    {
        assert!(!told(&[file(p, QUERY)], &at(n)).contains("by hand"), "{p} {n}");
    }
}

/// What 46-counter-service wrote in attempt six of a later run, cut down.
const PARTS: &str = "    def do_POST(self):\n        # p = self.path.split('/')\n        \
    parts = self.path.split('/')\n        if parts[2] != 'incr':\n";

#[test]
fn a_path_split_by_slash_is_shown_the_parts_of_the_path_asked_for() {
    let failed = ">       assert raw(port, \"POST\", \"/counters/hits/incr?x=1\") == (200, {})\n\
        E   <p>Error code: 404</p>\n";
    let note = told(&[file("src/counters/server.py", PARTS)], failed);
    assert!(
        note.contains(
            "In src/counters/server.py, line 3, `parts = self.path.split('/')`: \
        for the /counters/hits/incr the test asked for, the split gives ['', 'counters', \
        'hits', 'incr'], so index 0"
        ),
        "{note}"
    );
    assert_eq!(note.matches("the split gives").count(), 1, "{note}");
    for (p, r) in [
        ("src/counters/server.py", failed.replace("404", "500")),
        ("src/counters/server.js", failed.to_string()),
        ("src/counters/server.py", failed.replace(">  ", "   ")),
        ("src/counters/server.py", failed.replace("/counters/hits/incr", "/counters")),
        ("src/counters/server.py", failed.replace("\"POST\", \"/", "\"POST\", \"/ ")),
    ] {
        assert!(!told(&[file(p, PARTS)], &r).contains("the split gives"), "{p} {r}");
    }
}
