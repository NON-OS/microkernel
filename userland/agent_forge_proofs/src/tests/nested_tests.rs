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

//! A name a test cannot import from a written module that defines it only
//! inside a class or a function is named to the next attempt, with its line
//! and what it sits in; a name defined at the top level, one inside an if,
//! one in a file not written, and a report with no such error say nothing.

use agent_forge::forge::{nested, red, Applied};
use agent_forge::tree::Change;

fn file(path: &str, text: &str) -> Change {
    Change { path: path.into(), before: None, after: Some(text.as_bytes().to_vec()) }
}

/// What 50-pubsub wrote in its first attempt, cut to the class.
const PUBSUB: &str = "import socket\nimport threading\n\nclass PubSubServer:\n    \
    def __init__(self):\n        self.lock = threading.Lock()\n\n    \
    def start_server(self, port: int = 0) -> Tuple[int, Callable[[], None]]:\n        \
    return 0, None\n";

/// The line of its report, as pytest wrote it.
const REPORT: &str = "E   ImportError: cannot import name 'start_server' from 'pubsub.server' \
    (/tmp/wt/src/pubsub/server.py)\n";

#[test]
fn a_name_defined_only_inside_a_class_is_named_with_its_line() {
    let change = [file("src/pubsub/server.py", PUBSUB)];
    let note = nested(&change, REPORT);
    assert!(note.contains("In src/pubsub/server.py, start_server is defined at line 8"), "{note}");
    assert!(note.contains("inside class PubSubServer"), "{note}");
    assert!(note.contains("`from pubsub.server import start_server`"), "{note}");
    assert_eq!(nested(&change, &format!("{REPORT}{REPORT}")), note, "said once");
    let told = red(&change, &Applied::default(), "", REPORT, None);
    assert!(told.ends_with(&note), "the next attempt is told it: {told}");
}

#[test]
fn a_function_inside_a_function_is_named_as_such() {
    let inner = "def make():\n    async def start_server(port=0):\n        return 0\n";
    let note = nested(&[file("src/pubsub/server.py", inner)], REPORT);
    assert!(note.contains("line 2 inside function make"), "{note}");
}

#[test]
fn a_top_level_name_an_if_another_file_or_no_such_error_says_nothing() {
    let top = format!(
        "{PUBSUB}\ndef start_server(port=0):\n    return PubSubServer().start_server(port)\n"
    );
    let assigned = format!("{PUBSUB}\nstart_server = PubSubServer().start_server\n");
    let guarded =
        "import sys\nif sys.version_info > (4,):\n    def start_server(port=0):\n        pass\n";
    for text in [top.as_str(), assigned.as_str(), guarded] {
        assert_eq!(nested(&[file("src/pubsub/server.py", text)], REPORT), "", "{text}");
    }
    assert_eq!(nested(&[file("src/pubsub/client.py", PUBSUB)], REPORT), "");
    assert_eq!(nested(&[file("src/pubsub/server.py", PUBSUB)], "E   ImportError: no module\n"), "");
}
