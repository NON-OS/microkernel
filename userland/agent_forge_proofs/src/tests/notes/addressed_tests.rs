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

//! A return of the whole bound address is named when the report shows a
//! tuple used as a port; an indexed address, another error, a test file
//! and a line that is no return say nothing.

use agent_forge::forge::{red, Applied};
use agent_forge::tree::Change;

fn told(path: &str, text: &str, report: &str) -> String {
    let c = Change { path: path.into(), before: None, after: Some(text.as_bytes().to_vec()) };
    red(&[c], &Applied::default(), "", report, None)
}

const SERVER: &str = "def start_server(port=0):\n    server = HTTPServer(('', port), H)\n    \
    return server.server_address, lambda: server.shutdown()\n";
const REPORT: &str = "E       OSError: Int or String expected\n";

#[test]
fn names_a_return_of_the_whole_address() {
    let said = told("src/shorty/server.py", SERVER, REPORT);
    let want = "In src/shorty/server.py, line 3, `return server.server_address, lambda: \
                server.shutdown()` returns server_address, which is the (host, port) pair, \
                where the caller wants the port. Return server_address[1].";
    assert!(said.contains(want), "{said}");
    let sock = "def start(s):\n    return s.getsockname(), stop\n";
    let tuple = "TypeError: 'tuple' object cannot be interpreted as an integer\n";
    assert!(told("src/a.py", sock, tuple).contains("Return getsockname()[1]."));
}

#[test]
fn an_indexed_address_another_error_or_a_test_file_says_nothing() {
    let indexed = SERVER.replace("server_address,", "server_address[1],");
    let assigned = "def f(s):\n    addr = s.server_address\n    return 1\n";
    for (path, text, report) in [
        ("src/shorty/server.py", indexed.as_str(), REPORT),
        ("src/shorty/server.py", assigned, REPORT),
        ("src/shorty/server.py", SERVER, "E   KeyError: 'x'\n"),
        ("tests/test_server.py", SERVER, REPORT),
        ("src/shorty/server.js", SERVER, REPORT),
    ] {
        assert!(!told(path, text, report).contains("(host, port) pair"), "{path} {text}");
    }
}
