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
//! A line after the __init__ of the base in the __init__ of a request
//! handler is named; one before it, an __init__ that ends with the base,
//! a class that is no handler, a method after __init__, a class after the
//! handler, with or without an __init__ of its own, and a file that is no
//! Python say nothing.

use agent_forge::forge::{red, Applied};
use agent_forge::tree::Change;

fn file(path: &str, text: &str) -> Change {
    Change { path: path.into(), before: None, after: Some(text.as_bytes().to_vec()) }
}

/// What 49-health-retry wrote, cut to the lines that matter.
const HANDLER: &str = "class HealthCheckHandler(http.server.SimpleHTTPRequestHandler):\n    \
    def __init__(self, *args, **kwargs):\n        super().__init__(*args, **kwargs)\n\n        \
    # counted after the answer\n        self.server.failures -= 1\n        \
    self.server.health_requests += 1\n\n    def do_GET(self):\n        self.send_response(200)\n\nclass Store:\n    def __init__(self):\n        super().__init__()\n        self.n = 0\n";

fn told(text: &str, path: &str) -> String {
    red(&[file(path, text)], &Applied::default(), "", "assert 200 == 503\n", None)
}

#[test]
fn a_line_after_the_base_init_is_named() {
    let said = told(HANDLER, "src/health/server.py");
    let want = "In src/health/server.py, line 6: `self.server.failures -= 1` comes after the \
                __init__ of the base of HealthCheckHandler, which handles the whole request \
                before it returns";
    assert!(said.contains(want), "{said}");
    assert_eq!(said.matches("comes after the __init__").count(), 1, "{said}");
    let kept = "class Handler(BaseHTTPRequestHandler):\n    def __init__(self, *a):\n        \
                super().__init__(*a)\n        self.a.b = 1\n        self.kv = self.server.kv\n";
    let said = told(kept, "src/x/server.py");
    assert!(said.contains("line 4: `self.a.b = 1` comes after") && !said.contains("makes a new"));
}

#[test]
fn work_before_the_base_and_other_classes_say_nothing() {
    let ends = HANDLER.replace(
        "        self.server.failures -= 1\n        self.server.health_requests += 1\n",
        "",
    );
    let bare = "class H(BaseHTTPRequestHandler):\n    def do_GET(self):\n        pass\n\nclass Store:\n    def __init__(self):\n        super().__init__()\n        self.n = 0\n";
    let plain = HANDLER.replace("(http.server.SimpleHTTPRequestHandler)", "(Base)");
    let before = ends.replace(
        "        super().__init__(*args, **kwargs)\n",
        "        self.count = 0\n        super().__init__(*args, **kwargs)\n",
    );
    for (text, path) in [(ends.as_str(), "s.py"), (before.as_str(), "s.py")].into_iter().chain([
        (bare, "s.py"),
        (plain.as_str(), "s.py"),
        (HANDLER, "s.txt"),
    ]) {
        assert!(!told(text, path).contains("comes after the __init__"), "{path} {text}");
    }
}

/// What 41-kv-store wrote in attempt five of a run, cut down.
const STORE: &str = "class KVHandler(http.server.SimpleHTTPRequestHandler):\n    \
    def __init__(self, *args, **kwargs):\n        super().__init__(*args, **kwargs)\n        \
    self.server.kv_store = KVStore()\n";

#[test]
fn a_value_bound_after_the_base_is_to_be_made_with_the_server() {
    let said = told(STORE, "src/kvstore/server.py");
    let want = "Delete the __init__ of KVHandler whole, as the base does all it needs, make it \
                once where the server is made, as server.kv_store = KVStore(), and read \
                self.server.kv_store in do_GET and do_POST.";
    assert!(said.contains(want), "{said}");
    let more = told(&format!("{STORE}\n        # kept\n        self.n = 0\n"), "s.py");
    assert!(more.contains("Delete line 4, make it once where the server is made"), "{more}");
    assert!(!said.contains("Do that work in do_GET"), "{said}");
    let own = told(&STORE.replace("self.server.kv_store", "# own\n        self.cache"), "s.py");
    assert!(own.contains("all it needs, make it once where the server is made, as server.cache"));
    let changed = told(HANDLER, "s.py");
    assert!(changed.contains("Do that work in do_GET or do_POST, where the request is answered."));
    assert!(!changed.contains("made again"), "{changed}");
    let deep = told(&STORE.replace("self.server.kv_store", "self.server.a.b"), "s.py");
    assert!(deep.contains("Do that work in do_GET") && !deep.contains("made again"), "{deep}");
}

/// What 41-kv-store wrote in attempt six of a later run, cut down: the store
/// made with the server, and the line that makes it again kept.
const BOTH: &str = "class KVHandler(http.server.SimpleHTTPRequestHandler):\n    \
    def __init__(self, *args, **kwargs):\n        super().__init__(*args, **kwargs)\n        \
    self.server.kv_store = KVStore()\n\ndef start_server(port=0):\n    \
    # httpd.kv_store = None\n    httpd = socketserver.TCPServer((\"\", port), KVHandler)\n    \
    httpd.kv_store = KVStore()\n";

#[test]
fn a_value_made_with_the_server_names_the_late_line_to_delete() {
    let said = told(BOTH, "src/kvstore/server.py");
    let want = "Line 9 makes it once already, as `httpd.kv_store = KVStore()`: delete the \
                __init__ of KVHandler whole, as the base does all it needs.";
    assert!(said.contains(want), "{said}");
    let more =
        told(&BOTH.replace("KVStore()\n\ndef", "KVStore()\n        self.n = 0\n\ndef"), "s.py");
    let line = "Line 10 makes it once already, as `httpd.kv_store = KVStore()`: delete line 4, \
                the line that makes it again.";
    assert!(more.contains(line), "{more}");
    assert!(!said.contains("make it once where"), "{said}");
    // The same value bound on `self` in another method is no server.
    let own = BOTH.replace("    httpd.kv_store = KVStore()\n", "    self.kv_store = KVStore()\n");
    assert!(told(&own, "s.py").contains("as the base does all it needs, make it once where"));
    // Nor is a plain name of the same word.
    let plain = BOTH.replace("    httpd.kv_store = KVStore()\n", "    kv_store = KVStore()\n");
    assert!(told(&plain, "s.py").contains("as the base does all it needs, make it once where"));
}
