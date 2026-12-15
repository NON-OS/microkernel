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

//! A name a function reads above the line that binds it is named with that
//! line, for each way of binding; a name bound only in another function, a
//! file not written, or a report with no such error says nothing.

use agent_forge::forge::{red, Applied};
use agent_forge::tree::Change;

/// What 49-health-retry wrote in attempt five of a run, cut down.
const SERVER: &str = "def handler():\n    server = 1\n\n\
    def start_server(port=0, fail_first=0):\n    server.failures = fail_first\n    \
    if port:\n        pass\n\n    server = socketserver.TCPServer((\"127.0.0.1\", port), h)\n    \
    return server\n";

/// Its report, cut down.
const REPORT: &str = ">       server.failures = fail_first\n\
    E       UnboundLocalError: cannot access local variable 'server' where it is not \
    associated with a value\n\nsrc/healthcheck/server.py:5: UnboundLocalError\n";

fn told(text: &str, report: &str) -> String {
    let after = Some(text.as_bytes().to_vec());
    let change = Change { path: "src/healthcheck/server.py".into(), before: None, after };
    red(&[change], &Applied::default(), "", report, None)
}

#[test]
fn a_name_read_above_its_binding_is_named_with_that_line() {
    let said = told(SERVER, REPORT);
    let want = "In src/healthcheck/server.py, line 5, `server.failures = fail_first` reads \
                server, and line 9 below it, `server = socketserver.TCPServer((\"127.0.0.1\", \
                port), h)`, binds server: a name bound anywhere in a function is local to all \
                of it, so line 5 reads a server that does not exist yet. Move line 5 below \
                line 9.";
    assert!(said.contains(want), "{said}");
    let old = REPORT.replace(
        "cannot access local variable 'server' where it is not associated with a value",
        "local variable 'server' referenced before assignment",
    );
    assert!(told(SERVER, &old).contains("Move line 5 below line 9."), "{old}");
    for (bind, m) in [
        ("server, port = make(), 1", 9),
        ("for server in pool:", 9),
        ("with open(p) as server:", 9),
        ("with a() as x, b() as server:", 9),
        ("with (open(p) as server):", 9),
    ] {
        let text =
            SERVER.replace("server = socketserver.TCPServer((\"127.0.0.1\", port), h)", bind);
        assert!(told(&text, REPORT).contains(&format!("below line {m}.")), "{bind}");
    }
}

#[test]
fn a_binding_elsewhere_or_no_such_error_says_nothing() {
    let later = "server = socketserver.TCPServer((\"127.0.0.1\", port), h)\n    return server\n";
    let outside = SERVER.replace(later, "return 1\n\ndef other():\n    server = 2\n");
    for (text, report) in [
        (outside, REPORT.to_string()),
        (
            SERVER.replace("    server = socketserver", "    make(server = socketserver"),
            REPORT.to_string(),
        ),
        (
            SERVER.replace("    server = socketserver", "    servers = socketserver"),
            REPORT.to_string(),
        ),
        (SERVER.to_string(), REPORT.replace("src/healthcheck/server.py:5", "src/other.py:5")),
        (
            SERVER.to_string(),
            REPORT.replace("src/healthcheck/server.py:5", "src/healthcheck/server.py:x"),
        ),
        (SERVER.to_string(), REPORT.replace("'server'", "server")),
        (SERVER.to_string(), REPORT.replace(": UnboundLocalError\n", ": NameError\n")),
        (SERVER.to_string(), REPORT.replace("server.py:5", "server.py:99")),
    ] {
        assert!(!told(&text, &report).contains("does not exist yet"), "{text}\n{report}");
    }
}
