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
//! A Python request handler class whose __init__ sets data on self is
//! named to the next attempt with the line and the attributes; data set in
//! its other methods, a class that handles no request, a handler with no
//! such __init__, and files that are not Python or were taken away say
//! nothing.

use agent_forge::forge::{fresh, red, Applied};
use agent_forge::tree::Change;

fn file(path: &str, text: &str) -> Change {
    Change { path: path.into(), before: None, after: Some(text.as_bytes().to_vec()) }
}

/// What 43-url-shortener wrote in its last attempt, cut to the class.
const SHORTENER: &str = "import json\n\nclass URLShortenerRequestHandler(\
    http.server.BaseHTTPRequestHandler):\n    def __init__(self, *args, **kwargs):\n        \
    self.urls = {}\n# the next code\n        self.auto_code = 1\n        \
    super().__init__(*args, **kwargs)\n\n    def do_POST(self):\n        \
    self.sent = True\n        if self.path == '/shorten':\n            self.reply = None\n";

/// What 46-counter-service wrote, with a class after it that is no handler.
const COUNTER: &str = "class CounterHandler(Quiet, http.server.SimpleHTTPRequestHandler):\
    \n    def __init__(self, *args, **kwargs):\n        self.counters = {}\n\n        \
    self.counters_lock = threading.Lock()\n        super().__init__(*args, **kwargs)\n\
    class Store:\n    def __init__(self):\n        self.items = {}\n";

#[test]
fn a_handler_that_keeps_data_in_its_init_is_named() {
    let note = fresh(&[file("src/shortener/server.py", SHORTENER)]);
    assert_eq!(
        note,
        "\nIn src/shortener/server.py, line 5: the server makes a new \
         URLShortenerRequestHandler for each request, so what its __init__ sets \
         (self.urls, self.auto_code) starts again on every request, and what one request \
         stores the next does not see. Keep that data on the one server: where the server \
         is made, set it there once, as server.urls = ..., and in the methods of \
         URLShortenerRequestHandler read and change self.server.urls, since self.server is \
         that same server for every request.\n"
    );
    let told =
        red(&[file("src/shortener/server.py", SHORTENER)], &Applied::default(), "", "", None);
    assert!(told.ends_with(&note), "the next attempt is told it: {told}");
    let note = fresh(&[file("src/counters/server.py", COUNTER)]);
    assert!(note.contains("line 3: the server makes a new CounterHandler"), "{note}");
    assert!(note.contains("(self.counters, self.counters_lock)"), "{note}");
    let notes = "class NotesHandler(http.server.SimpleHTTPRequestHandler):\n    \
                 def __init__(self, *args, **kwargs):\n        \
                 self.notes: Dict[int, Dict[str, str]] = {}\n        self.next_id = 1\n        \
                 self.seen: int\n";
    let note = fresh(&[file("src/notes/server.py", notes)]);
    assert!(note.contains("line 3:") && note.contains("(self.notes, self.next_id)"), "{note}");
}

#[test]
fn data_outside_a_handler_init_says_nothing() {
    let plain = "class Handler(BaseHTTPRequestHandler):\n    def do_GET(self):\n        \
                 self.store = {}\n        return self.server.kv\n";
    let other = "class Handler(Base):\n    def __init__(self):\n        self.store = {}\n";
    for text in [plain, other] {
        assert_eq!(fresh(&[file("src/x/server.py", text)]), "", "{text}");
    }
    assert_eq!(fresh(&[file("src/x/server.js", SHORTENER)]), "", "not Python");
    let gone = Change { path: "src/x/server.py".into(), before: Some(b"x".to_vec()), after: None };
    assert_eq!(fresh(&[gone]), "", "taken away");
}

/// What 41-kv-store wrote in its fourth attempt, cut to the class.
const KV: &str =
    "class KVHandler(BaseHTTPRequestHandler):\n    def __init__(self, *args, **kw):\n        \
    self.server.kv_store = KVStore()\n        self.server.hits = 0\n        \
    super().__init__(*args, **kw)\n";

/// What 48-notes-api wrote in its second attempt, cut to the class.
const OWN: &str = "class H(BaseHTTPRequestHandler):\n    def __init__(self, server, *a):\n\
                   \x20       self.server = server\n        self.server == server\n    def do_GET(self):\n\
                   \x20       self.server = 1\nclass S:\n    def __init__(self):\n        self.server = 2\n";

/// What 41-kv-store wrote in a third attempt of a later run, cut to the class.
const READ: &str =
    "class KVHandler(SimpleHTTPRequestHandler):\n    def __init__(self, *args, **kwargs):\n        \
    self.kv_store = self.server.kv_store\n        super().__init__(*args, **kwargs)\n";

#[test]
fn a_handler_that_uses_the_server_before_its_base_is_told_it_is_not_there() {
    let said = |name: &str| {
        format!(
            "\nIn src/kvstore/server.py, line 3: the __init__ of KVHandler uses \
             self.server.{name} before the __init__ of its base, which alone sets self.server \
             and answers the request: self.server is not there yet, so every request fails. \
             Set server.{name} = ... where the server is made; read it in do_GET and the like.\n"
        )
    };
    assert_eq!(fresh(&[file("src/kvstore/server.py", KV)]), said("kv_store"));
    assert_eq!(fresh(&[file("src/kvstore/server.py", READ)]), said("kv_store"), "a read alone");
    let seen = READ.replace("self.kv_store = self.server.kv_store", "self.server.seen == 1");
    assert_eq!(fresh(&[file("src/kvstore/server.py", &seen)]), said("seen"), "a compare");
    let both = format!("{KV}        self.store = {{}}\n");
    let note = fresh(&[file("src/kvstore/server.py", &both)]);
    assert!(note.starts_with(&said("kv_store")));
    assert!(note.contains("line 6: the server makes a new KVHandler"), "{note}");
    let own = |p: &str| red(&[file(p, OWN)], &Applied::default(), "", "", None);
    let told = own("src/notes/server.py");
    assert!(told.contains("line 3: the __init__ of H sets") && !told.contains("(self.server)"));
    assert_eq!(told.matches("itself").count(), 1, "{told}");
    assert!(!own("src/notes/server.js").contains("itself"), "not Python");
    let typed = |to: &str| OWN.replace("self.server = server", to);
    let told = |t: &str| red(&[file("s.py", &typed(t))], &Applied::default(), "", "", None);
    assert!(told("self.server: S = server").contains("line 3: the __init__ of H sets self.server"));
    assert!(!told("self.server: S").contains("line 3: the __init__ of H sets self.server"));
}
