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
//! A path split at '?' that a test traceback runs through is told to
//! parse the query with the standard library, with why the split fails;
//! a split the traceback does not reach says nothing.

use agent_forge::forge::{red, Applied};
use agent_forge::tree::Change;

/// What 45-message-board wrote in attempt six, cut to the lines that matter.
const SERVER: &str = "class H:\n    def do_GET(self):\n        \
    query = self.path.split('?')[1]\n        path = self.path.split(\"?\")[0]\n";

/// The traceback of its server, as pytest captured it.
const REPORT: &str = "  File \"/tmp/wt/src/board/server.py\", line 3, in do_GET\n    \
    query = self.path.split('?')[1]\nIndexError: list index out of range\n";

fn told(text: &str, report: &str) -> String {
    let change = Change {
        path: "src/board/server.py".into(),
        before: None,
        after: Some(text.as_bytes().to_vec()),
    };
    red(&[change], &Applied::default(), "", report, None)
}

#[test]
fn a_path_split_at_a_question_mark_is_told_to_parse_the_query() {
    let note = told(SERVER, REPORT);
    let said = "In src/board/server.py, line 3, `query = self.path.split('?')[1]` parses the \
                query by hand: with no query the path holds no '?', so its split is one part \
                and [1] is out of range. Parse it with the standard library";
    assert!(note.contains(said), "{note}");
    let quoted = REPORT.replace("line 3,", "line 4,");
    assert!(told(SERVER, &quoted).contains("line 4, `path = self.path.split(\"?\")[0]`"));
    let amp = SERVER.replace("split('?')[1]", "split('&')");
    assert!(told(&amp, REPORT).contains("''.split('&') is ['']"), "the split at '&'");
    let dq = SERVER.replace("split('?')[1]", "split(\"&\")");
    assert!(told(&dq, REPORT).contains("''.split('&') is ['']"), "the split at \"&\"");
}

#[test]
fn a_split_no_traceback_reaches_says_nothing() {
    let elsewhere = REPORT.replace("line 3,", "line 9,");
    assert!(!told(SERVER, &elsewhere).contains("parses the query by hand"));
}
