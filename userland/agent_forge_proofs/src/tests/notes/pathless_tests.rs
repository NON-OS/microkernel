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

//! A written do_ method that never reads the path is named when the log of
//! the report shows its method asked of two routes or more; a method that
//! reads the path, or calls a method of its class that does, a log of one
//! route, another method, a commented read and a def outside a class say
//! nothing.

use agent_forge::forge::{red, Applied};
use agent_forge::tree::Change;

fn file(path: &str, text: &str) -> Change {
    Change { path: path.into(), before: None, after: Some(text.as_bytes().to_vec()) }
}

/// A health server that answers every GET alike, cut to the lines that matter.
const SERVER: &str = "import json\n\nclass Handler(http.server.SimpleHTTPRequestHandler):\n    \
    def do_GET(self):\n        self.server.health_requests += 1\n        \
    self.send_response(200)\n\n    def do_POST(self):\n        if self.path == '/fail':\n            \
    self.send_response(200)\n\ndef start_server(port=0):\n    return port\n";

/// The log lines of its report, as the server wrote them.
const LOG: &str = "127.0.0.1 - - [<time>] \"GET /health HTTP/1.1\" 503 -\n\
    127.0.0.1 - - [<time>] \"GET /health HTTP/1.1\" 200 -\n\
    127.0.0.1 - - [<time>] \"GET /stats?all=1 HTTP/1.1\" 200 -\n\
    127.0.0.1 - - [<time>] \"POST /fail HTTP/1.1\" 200 -\n";

fn told(text: &str, report: &str) -> String {
    red(&[file("src/healthcheck/server.py", text)], &Applied::default(), "", report, None)
}

#[test]
fn a_handler_that_never_reads_the_path_is_named() {
    let said = told(SERVER, LOG);
    let want = "In src/healthcheck/server.py, line 4, `def do_GET(self):` never reads \
                self.path, so it answers every GET alike: the test asked GET /health and \
                /stats, and each was answered as one.";
    assert!(said.contains(want), "{said}");
    assert_eq!(said.matches("never reads self.path").count(), 1, "{said}");
    let get = "    def do_GET(self):\n        self.server.health_requests += 1\n        \
               self.send_response(200)\n\n";
    let after = SERVER
        .replace(get, "")
        .replace("\n\ndef start_server", &format!("\n\n{get}def start_server"));
    assert!(told(&after, LOG).contains("line 8, `def do_GET(self):` never reads"), "{after}");
    let last = SERVER.split("\n\ndef start_server").next().unwrap_or_default();
    assert!(told(last, LOG).contains(want), "a class at the end of the file");
}

#[test]
fn a_handler_that_reads_the_path_itself_or_by_a_helper_says_nothing() {
    let routed = SERVER.replace("+= 1\n", "+= 1\n        if self.path == '/stats':\n");
    let helper = SERVER.replace("+= 1\n", "+= 1\n        self.route()\n").replace(
        "\n\ndef start_server",
        "\n\n    def route(self):\n        return urlsplit(self.path)\n\ndef start_server",
    );
    for text in [routed, helper] {
        assert!(!told(&text, LOG).contains("never reads self.path"), "{text}");
    }
}

#[test]
fn other_logs_methods_and_files_say_nothing() {
    let commented = SERVER.replace("+= 1\n", "+= 1\n        # self.path was read here\n");
    let calls = SERVER.replace("+= 1\n", "+= 1\n        self.send_it()\n").replace(
        "\n\ndef start_server",
        "\n\n    def send_it(self):\n        return 1\n\ndef start_server",
    );
    for text in [commented, calls] {
        assert!(told(&text, LOG).contains("never reads self.path"), "{text}");
    }
    let flat = SERVER.replace("class Handler(http.server.SimpleHTTPRequestHandler):\n", "");
    for (text, log) in [
        (SERVER.to_string(), LOG.replace("/stats?all=1", "/health")),
        (SERVER.replace("do_GET", "do_PUT"), LOG.to_string()),
        (SERVER.to_string(), LOG.replace(" HTTP/1.1", "")),
        (SERVER.to_string(), LOG.replace("/stats?all=1 HTTP/1.1", "/stats?all=1 HTTP")),
        (SERVER.to_string(), LOG.replace("/stats?all=1", "stats")),
        (flat, LOG.to_string()),
    ] {
        assert!(!told(&text, &log).contains("never reads self.path"), "{text}{log}");
    }
    let other = red(&[file("s.txt", SERVER)], &Applied::default(), "", LOG, None);
    assert!(!other.contains("never reads self.path"));
}
