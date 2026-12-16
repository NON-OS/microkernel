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

//! A name a function reads and never sets is named with the names it does
//! set, when the report holds its NameError at that line; not a module, a
//! name the function sets, or a line outside any function.

use agent_forge::forge::{red, Applied};
use agent_forge::tree::Change;

fn told(text: &str, report: &str) -> String {
    let after = Some(text.as_bytes().to_vec());
    let c = Change { path: "src/healthcheck/server.py".into(), before: None, after };
    red(&[c], &Applied::default(), "", report, None)
}

/// What 49-health-retry wrote in attempt three of a run, cut down.
const SERVER: &str = "def start_server(port=0, fail_first=0):\n    \
    httpd = socketserver.TCPServer((\"127.0.0.1\", port), Handler)\n    \
    port = httpd.server_address[1]\n    \
    server.failures = fail_first\n    \
    thread, other = make(httpd)\n\n\
    def later():\n    \
    server.x = 1\nextra = 2\n\n\
    def put(self, key, *rest):\n    \
    store.add(key)\n";

fn report(name: &str, row: u16) -> String {
    format!(
        "E       NameError: name '{name}' is not defined\n\
         src/healthcheck/server.py:{row}: NameError\n"
    )
}

#[test]
fn a_name_the_function_never_sets_is_named_with_those_it_sets() {
    let note = told(SERVER, &report("server", 4));
    let want = "In src/healthcheck/server.py, line 4, `server.failures = fail_first` reads \
                server, which start_server never sets: the names it sets are port, \
                fail_first, httpd, thread, other.";
    assert!(note.contains(want), "{note}");
    let note = told(SERVER, &report("store", 12));
    assert!(note.contains("put never sets: the names it sets are key, rest."), "{note}");
}

#[test]
fn a_module_a_set_name_or_a_bare_line_is_not_named() {
    for (name, row) in [("json", 4), ("httpd", 4), ("server", 7), ("server", 8), ("server", 99)] {
        let note = told(SERVER, &report(name, row));
        assert!(!note.contains("never sets"), "{name} {row}: {note}");
    }
    let note =
        told(&SERVER.replace("    server.failures", "server.failures"), &report("server", 4));
    assert!(!note.contains("never sets"), "{note}");
}

#[test]
fn only_an_import_that_binds_the_name_counts() {
    let unbound =
        ["import http.server\n", "from x import (a, server_x)\n", "y = 1  # import server\n"];
    for head in unbound {
        let note = told(&format!("{head}{SERVER}"), &report("server", 5));
        assert!(note.contains("server, which start_server never sets"), "{head}{note}");
    }
    let bound =
        ["from app import (server)\n", "import app.web as  server\n", "import server.sub\n"];
    for head in bound {
        let note = told(&format!("{head}{SERVER}"), &report("server", 5));
        assert!(!note.contains("never sets"), "{head}{note}");
    }
}
