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

//! An answer set and left before it is sent is named when the test read
//! nothing where it wanted that answer; an answer sent first, one sent
//! after the loop a break leaves, another answer, a report with no empty
//! read and a test file say nothing.

use agent_forge::forge::{red, Applied};
use agent_forge::tree::Change;

/// What 44-line-server wrote in attempt five of a run, cut down.
const SERVER: &str =
    "def handle(conn):\n    for line in f:\n        if command == 'QUIT':\n            \
    response = 'BYE'\n            conn.close()\n            break\n        else:\n            \
    response = 'ERR'\n        conn.sendall(response.encode() + b'\\n')\n    conn.close()\n";

/// The error line of its report.
const EMPTY: &str = "E           AssertionError: assert b'' == b'BYE\\n'\n";

fn told(path: &str, text: &str, report: &str) -> String {
    let change = Change { path: path.into(), before: None, after: Some(text.as_bytes().to_vec()) };
    red(&[change], &Applied::default(), "", report, None)
}

#[test]
fn an_answer_left_before_it_is_sent_is_named() {
    let note = told("src/linesrv/server.py", SERVER, EMPTY);
    let want = "In src/linesrv/server.py, line 4, `response = 'BYE'` sets the answer the test \
                wanted, and line 6, `break`, leaves before any line sends it";
    assert!(note.contains(want), "{note}");
    let text = EMPTY.replace("b'' == b'BYE\\n'", "'' == 'BYE'");
    assert!(told("s.py", &SERVER.replace("'BYE'", "\"BYE\""), &text).contains("line 6, `break`"));
    for exit in ["continue", "return", "return None"] {
        let left = told("s.py", &SERVER.replace("break", exit), EMPTY);
        assert!(left.contains(&format!("line 6, `{exit}`, leaves")), "{exit}: {left}");
    }
}

#[test]
fn an_answer_sent_or_not_wanted_says_nothing() {
    let quiet = |path: &str, text: &str, report: &str| {
        let note = told(path, text, report);
        assert!(!note.contains("sets the answer the test wanted"), "{text} {report}: {note}");
    };
    quiet(
        "s.py",
        &SERVER.replace("conn.close()\n            break", "conn.sendall(b)\n            break"),
        EMPTY,
    );
    quiet("s.py", &SERVER.replace("\n    conn.close()", "\n    conn.sendall(response)"), EMPTY);
    quiet(
        "s.py",
        &SERVER.replace("            break\n", "        x = 1\n            break\n"),
        EMPTY,
    );
    quiet("s.py", SERVER, &EMPTY.replace("BYE", "OK"));
    quiet("s.py", SERVER, &EMPTY.replace("b'' ==", "b'x' =="));
    quiet("s.py", &SERVER.replace("'BYE'", "''"), "E   assert b'' == b'\\n'\n");
    let wrote = SERVER.replace("conn.close()\n            break", "w.write(b)\n            break");
    quiet("s.py", &wrote, EMPTY);
    quiet("s.py", &SERVER.replace("\n    conn.close()", "\n    w.write(response)"), EMPTY);
    let waited = SERVER.replace("for line in f:", "while True:");
    quiet("s.py", &waited.replace("\n    conn.close()", "\n    conn.sendall(response)"), EMPTY);
    quiet("tests/s.py", SERVER, EMPTY);
    quiet("s.js", SERVER, EMPTY);
}
