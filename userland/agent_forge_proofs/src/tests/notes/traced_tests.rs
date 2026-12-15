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

//! A repeated error is told with the line that raised it only when no note
//! read from the report names its cause: with such a note the plain repeat
//! is told, so the two do not point at different lines, and a note read
//! from the code alone does not count.

use agent_forge::forge::{red, Applied, SAME};
use agent_forge::tree::Change;

/// What 42-todo-api wrote in attempt four of a tier 5 run, cut down.
const SERVER: &str = "class TodoHandler(BaseHTTPRequestHandler):\n    \
    def __init__(self, *args, server=None, **kwargs):\n        \
    super().__init__(*args, **kwargs)\n\ndef start_server(port=0):\n    \
    server = Store()\n    \
    handler = lambda *args, **kwargs: TodoHandler(*args, server=server, **kwargs)\n";

/// Its report, cut down to the traceback of the server thread.
const REPORT: &str = "E   http.client.RemoteDisconnected: Remote end closed connection\n\
    Traceback (most recent call last):\n\
    TypeError: BaseRequestHandler.__init__() got multiple values for argument 'server'\n\
    src/todoapi/server.py:3: TypeError\n";

/// The repeat that names the line that raised the error.
const RAISED: &str = "the code that was written raises it: src/todoapi/server.py line 3";

/// What the second of two attempts that wrote `files` and failed with
/// `report` is told.
fn twice(files: &[(&str, &str)], report: &str) -> String {
    let change: Vec<Change> = (files.iter())
        .map(|(p, t)| Change {
            path: (*p).into(),
            before: None,
            after: Some(t.as_bytes().to_vec()),
        })
        .collect();
    let first = red(&change, &Applied::default(), "", report, None);
    red(&change, &Applied::default(), "", report, Some(&first))
}

#[test]
fn a_note_that_names_the_cause_keeps_the_plain_repeat() {
    let said = twice(&[("src/todoapi/server.py", SERVER)], REPORT);
    assert!(said.contains(SAME) && said.contains("somewhere else"), "{said}");
    assert!(said.contains("hands server to TodoHandler a second time"), "{said}");
    assert!(!said.contains(RAISED), "{said}");
    let bare = REPORT.replace("got multiple values for argument 'server'", "boom");
    let keys = ">       assert dist(g) == {'a': 0}\nE       Left contains 1 more item:\nE       {'z': 1}\n";
    let said = twice(&[("src/todoapi/server.py", SERVER)], &format!("{keys}{bare}"));
    assert!(said.contains(SAME) && !said.contains(RAISED), "{said}");
}

#[test]
fn with_no_such_note_the_line_that_raised_is_told() {
    let bare = REPORT.replace("got multiple values for argument 'server'", "boom");
    let said = twice(&[("src/todoapi/server.py", SERVER)], &bare);
    assert!(said.contains(RAISED), "{said}");
    let hidden = "class Cfg:\n    def __init__(self):\n        self.items = []\n\n    \
                  def items(self):\n        return 1\n";
    let both = twice(&[("src/todoapi/server.py", SERVER), ("src/cfg.py", hidden)], &bare);
    assert!(both.contains("hides") || both.contains("hidden"), "{both}");
    assert!(both.contains(RAISED), "{both}");
}
