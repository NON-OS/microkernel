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
//! A written handler line that compares self.path with a route is named
//! when the log of the report shows a request to that route with a query
//! answered 404; a 404 without a query, another route, a log line of 200
//! or 400, a commented line and a file that is no Python say nothing.

use agent_forge::forge::{red, Applied};
use agent_forge::tree::Change;

fn file(path: &str, text: &str) -> Change {
    Change { path: path.into(), before: None, after: Some(text.as_bytes().to_vec()) }
}

/// What 45-message-board wrote, cut to the lines that matter.
const SERVER: &str = "class Handler(BaseHTTPRequestHandler):\n    def do_GET(self):\n        \
    # if self.path == '/messages': was here\n        if self.path == '/messages':\n            \
    self.send_response(200)\n";

/// The log lines of its report, as the server wrote them.
const LOG: &str = "127.0.0.1 - - [13/Dec/2026 23:21:37] \"POST /messages HTTP/1.1\" 201 -\n\
    127.0.0.1 - - [13/Dec/2026 23:21:37] \"GET /messages?since=1 HTTP/1.1\" 404 -\n";

fn told(text: &str, path: &str, report: &str) -> String {
    red(&[file(path, text)], &Applied::default(), "", report, None)
}

#[test]
fn a_route_compared_with_a_path_that_holds_a_query_is_named() {
    let said = told(SERVER, "src/board/server.py", LOG);
    let want = "In src/board/server.py, line 4, `if self.path == '/messages':` compares \
                self.path, which holds the query too: for GET /messages?since=1 self.path is \
                '/messages?since=1', not '/messages', so the handler answered 404.";
    assert!(said.contains(want), "{said}");
    assert_eq!(said.matches("compares self.path").count(), 1, "{said}");
    let quoted = SERVER.replace("'/messages'", "\"/messages\"");
    assert!(told(&quoted, "s.py", LOG).contains("compares self.path"));
}

#[test]
fn other_logs_routes_and_files_say_nothing() {
    for log in [
        LOG.replace("?since=1", ""),
        LOG.replace("/messages?", "/posts?"),
        LOG.replace("\" 404", "\" 200"),
        LOG.replace("\" 404", "\" 400"),
    ] {
        assert!(!told(SERVER, "s.py", &log).contains("compares self.path"), "{log}");
    }
    assert!(!told(SERVER, "server.txt", LOG).contains("compares self.path"));
}
