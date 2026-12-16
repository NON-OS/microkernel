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

//! A dict the code itself reads as an object is named with the line that
//! reads it; the test is named only when no written frame is nearest.

use agent_forge::forge::{red, Applied, RETOLD};
use agent_forge::tree::Change;

fn told(text: &str, report: &str) -> String {
    told_after(text, report, None)
}

fn told_after(text: &str, report: &str, before: Option<&str>) -> String {
    let c = Change {
        path: "src/shorty/server.py".into(),
        before: None,
        after: Some(text.as_bytes().to_vec()),
    };
    red(&[c], &Applied::default(), "", report, before)
}

const SERVER: &str = "class S:\n    def do_POST(self):\n        \
    if code not in self.server.shortener.urls:\n            pass\n\n\
    def start():\n    httpd.shortener = {'urls': {}}\n";
const FRAME: &str = "  File \"/tmp/wt/src/shorty/server.py\", line 3, in do_POST\n    \
                     if code not in self.server.shortener.urls:\n";
const ERROR: &str = "AttributeError: 'dict' object has no attribute 'urls'\n";

#[test]
fn names_the_written_line_that_reads_the_key() {
    let said = told(SERVER, &format!("{FRAME}{ERROR}"));
    let want = "src/shorty/server.py, line 3, `if code not in self.server.shortener.urls:` \
                reads .urls as attributes, and src/shorty/server.py, line 7, gives it a dict";
    assert!(said.contains(want), "{said}");
    let looped = FRAME.replace("if code not in", "for line in");
    let said = told(SERVER, &format!("{looped}{ERROR}"));
    assert!(said.contains("line 3, `for line in self.server.shortener.urls:` reads"), "{said}");
}

#[test]
fn names_the_test_when_the_nearest_frame_is_not_written_code() {
    let library = "  File \"/usr/lib/python3/json.py\", line 9, in load\n    x\n";
    for report in [format!("{FRAME}{library}{ERROR}"), ERROR.to_string()] {
        let said = told(SERVER, &report);
        assert!(said.contains("The test reads .urls as attributes"), "{said}");
    }
}

#[test]
fn a_retold_note_quotes_its_code_whole() {
    let report = format!("{FRAME}{ERROR}");
    let said = told_after(SERVER, &report, Some(&told(SERVER, &report)));
    let want = format!(
        "{RETOLD} `src/shorty/server.py, line 3, `if code not in \
                        self.server.shortener.urls:` reads .urls as attributes, and"
    );
    assert!(said.contains(&want), "{said}");
}
