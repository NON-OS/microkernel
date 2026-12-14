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
//! A line stripped as it is read and then tested for the end of the
//! stream is named when a test got an empty answer; a read tested before
//! it is stripped, a report with no empty answer, a test for another name
//! and a file that is no Python say nothing.

use agent_forge::forge::{red, Applied};
use agent_forge::tree::Change;

fn file(path: &str, text: &str) -> Change {
    Change { path: path.into(), before: None, after: Some(text.as_bytes().to_vec()) }
}

fn told(path: &str, text: &str, report: &str) -> String {
    red(&[file(path, text)], &Applied::default(), "", report, None)
}

/// What 44-line-server wrote in attempt five of a later run, cut down.
const SERVER: &str = "def handle_client(conn, addr):\n    while True:\n        \
    data = conn.recv(1024).decode('utf-8').strip()\n        if not data:\n            \
    break\n        conn.sendall(b'x')\n";

/// The error line of its report.
const REPORT: &str = "E           AssertionError: assert '' == 'ERR unknown command'\n";

#[test]
fn a_line_stripped_before_the_end_test_is_named() {
    let note = told("src/linesrv/server.py", SERVER, REPORT);
    assert!(
        note.contains(
            "In src/linesrv/server.py, line 3, `data = conn.recv(1024).decode('utf-8').strip()` \
             strips the line it reads before line 4 tests it"
        ),
        "{note}"
    );
    let read = SERVER.replace("conn.recv(1024)", "f.readline()");
    assert!(told("src/a.py", &read, REPORT).contains("line 3, `data = f.readline()"), "readline");
    let bytes = REPORT.replace("assert '' ==", "assert b'' ==");
    assert!(told("src/a.py", SERVER, &bytes).contains("strips the line it reads"), "bytes");
}

#[test]
fn what_is_not_that_fault_says_nothing() {
    let quiet = |path: &str, text: &str, report: &str| {
        let note = told(path, text, report);
        assert!(!note.contains("strips the line it reads"), "{path} {text} {report}: {note}");
    };
    quiet("src/linesrv/server.js", SERVER, REPORT);
    quiet("src/linesrv/server.py", SERVER, &REPORT.replace("assert '' ==", "assert 'x' =="));
    quiet("src/linesrv/server.py", &SERVER.replace(".strip()", ""), REPORT);
    quiet("src/linesrv/server.py", &SERVER.replace("if not data:", "if not other:"), REPORT);
    quiet("src/linesrv/server.py", &SERVER.replace("conn.recv(1024)", "conn.peek(1024)"), REPORT);
    let tuple = SERVER.replace("data = conn", "data, more = conn");
    quiet("src/linesrv/server.py", &tuple.replace("if not data:", "if not data, more:"), REPORT);
}
