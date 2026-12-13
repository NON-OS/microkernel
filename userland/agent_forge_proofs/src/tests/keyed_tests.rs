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
//! no dict say nothing.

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
