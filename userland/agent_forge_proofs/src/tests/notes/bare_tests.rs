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
//! A written function with no return in its body is named when a failed
//! test line unpacked None from a call of it; one with a return, a nested
//! return, another error, another function, a test file and a file that
//! is no Python say nothing.

use agent_forge::forge::{red, Applied};
use agent_forge::tree::Change;

fn file(path: &str, text: &str) -> Change {
    Change { path: path.into(), before: None, after: Some(text.as_bytes().to_vec()) }
}

/// What 48-notes-api wrote in its last attempt, cut to the lines that matter.
const SERVER: &str = "class NotesServer:\n    def start(self, port):\n        \
    return port, stop\n\ndef start_server(port: int = 0):\n    notes_server = NotesServer()\n\n\
    def other():\n    return 1\n";

/// The lines of its report, as pytest wrote them.
const REPORT: &str = "    @pytest.fixture\n    def srv():\n>       port, stop = start_server(0)\n\
    \x20       ^^^^^^^^^^\nE       TypeError: cannot unpack non-iterable NoneType object\n";

fn told(text: &str, path: &str, report: &str) -> String {
    red(&[file(path, text)], &Applied::default(), "", report, None)
}

#[test]
fn a_function_unpacked_with_no_return_is_named() {
    let said = told(SERVER, "src/notes/server.py", REPORT);
    let want = "In src/notes/server.py, line 5, start_server ends with no return, so it gives \
                None, and the test unpacks what it gives: `port, stop = start_server(0)`.";
    assert!(said.contains(want), "{said}");
    assert_eq!(said.matches("ends with no return").count(), 1, "{said}");
    let method = REPORT.replace("= start_server(0)", "= app.start_server(0)");
    assert!(told(SERVER, "s.py", &method).contains("start_server ends with no return"));
}

#[test]
fn returns_other_errors_and_files_say_nothing() {
    let returned = SERVER.replace("NotesServer()\n\n", "NotesServer()\n    return 1, 2\n\n");
    let nested = SERVER
        .replace("NotesServer()\n\n", "NotesServer()\n\n    if port:\n        return 1, 2\n\n");
    let other = REPORT.replace("cannot unpack non-iterable NoneType object", "boom");
    let called = REPORT.replace("start_server(0)", "start(0)");
    for (text, path, report) in [
        (returned.as_str(), "s.py", REPORT),
        (nested.as_str(), "s.py", REPORT),
        (SERVER, "s.py", other.as_str()),
        (SERVER, "s.py", called.as_str()),
        (SERVER, "tests/s.py", REPORT),
        (SERVER, "s.txt", REPORT),
    ] {
        assert!(!told(text, path, report).contains("ends with no return"), "{path} {report}");
    }
}
