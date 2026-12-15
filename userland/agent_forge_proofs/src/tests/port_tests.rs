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

//! A written Python function that binds a server to a port that defaults
//! to 0 and returns that port unread is named to the next attempt; one
//! that reads the bound port, one that returns no port, a parameter that
//! is not bound, and files that are not Python say nothing. A server
//! bound again after it was made is named when the report holds the error.
//! A string a failed equality got is named where the code writes it.

use agent_forge::forge::{red, unread, Applied};
use agent_forge::tree::Change;

fn file(path: &str, text: &str) -> Change {
    Change { path: path.into(), before: None, after: Some(text.as_bytes().to_vec()) }
}

/// What 44-line-server wrote in its first attempt, cut to the function.
const LINESRV: &str = "def start_server(port=0):\n    if port == 0:\n        \
    port = 0  # Use any available port\n    \
    server_socket = socket.socket(socket.AF_INET, socket.SOCK_STREAM)\n    \
    server_socket.bind(('127.0.0.1', port))\n    server_socket.listen(5)\n    \
    stop_event = threading.Event()\n    \
    threading.Thread(target=lambda: server_socket.accept()).start()\n    \
    return (port, stop_event.set)\n";

#[test]
fn a_port_returned_as_given_is_named() {
    let note = unread(&[file("src/linesrv/server.py", LINESRV)], "");
    assert!(note.contains("In src/linesrv/server.py, line 9 returns port"), "{note}");
    assert_eq!(note.matches("returns port").count(), 1);
    let told = red(&[file("src/linesrv/server.py", LINESRV)], &Applied::default(), "", "", None);
    assert!(told.contains(&note), "the next attempt is told it: {told}");
}

#[test]
fn a_socketserver_on_a_typed_port_is_named_too() {
    let typed = "async def serve(host, port: int = 0):\n    \
        srv = socketserver.TCPServer((host, port), H)\n    return port, srv.shutdown\n";
    assert!(unread(&[file("src/s.py", typed)], "").contains("line 3 returns port"));
    let other_read = "def start(port=0):\n    s.bind(('', port))\n    \
        addr = s.getsockname()\n    return s.fileno(), port\n";
    assert!(unread(&[file("src/t.py", other_read)], "").contains("line 4 returns port"));
}

#[test]
fn a_port_read_back_or_not_returned_or_not_bound_is_fine() {
    let read = "def start(port=0):\n    s.bind(('', port))\n    \
        port = s.getsockname()[1]\n    return port\n";
    let address = "def start(port=0):\n    srv = TCPServer(('', port), H)\n    \
        host, port = srv.server_address\n    return port, srv.shutdown\n";
    let other = "def start(port=0):\n    s.bind(('', port))\n    return s.getsockname()[1]\n";
    let unbound = "def retry(times=0):\n    s.bind(('', 80))\n    return times\n";
    let ports = "def start(port=0):\n    s.bind(('', ports))\n    return port\n";
    let fixed = "def start(port=8080):\n    s.bind(('', port))\n    return port\n";
    let next = "def start(port=0):\n    s.bind(('', port))\n\ndef shown(port):\n    \
        return port\n";
    let [call, args] = ["return Server().start_server(port)", "return Server(H, port, True)"]
        .map(|r| file("src/b.py", &format!("def start_server(port=0):\n    {r}\n")));
    let quiet = [read, address, other, unbound, ports, fixed, next].map(|t| file("src/a.py", t));
    assert_eq!(unread(&[quiet.as_slice(), &[call, args]].concat(), ""), "");
    assert_eq!(unread(&[file("src/a.sh", LINESRV)], ""), "");
}

/// What 42-todo-api wrote in attempt six of a later run, cut to the call.
const TWICE: &str = "def start_server(port=0):\n    # s.server_bind()\n    \
    server = Server(0)\n    server.server_bind_at = 0\n    server.server.server_bind()\n    return server\n";

#[test]
fn a_server_bound_again_after_it_was_made_is_named() {
    let told = |p: &str, r: &str| red(&[file(p, TWICE)], &Applied::default(), "", r, None);
    let error = "E       OSError: [Errno 22] Invalid argument\n";
    let note = told("src/todoapi/server.py", error);
    assert!(
        note.contains(
            "In src/todoapi/server.py, line 5, `server.server.server_bind()` \
        binds the server a second time"
        ),
        "{note}"
    );
    assert!(!told("src/todoapi/server.py", "E   OSError: [Errno 98]\n").contains("second time"));
    assert!(!told("src/todoapi/server.js", error).contains("second time"), "not Python");
}

/// What 44-line-server wrote in attempt six of a later run, cut to the end.
const SAID: &str = "    if command == 'ECHO':\n        response = text\n    elif command == 'NO':\n\
    \x20       response = 'ERR unknown command'\n    else:\n        if not text:\n\
    \x20           text = 'x'\n        response = 'ERR unknown command'\n\
    \x20   # 'ERR unknown command'\n    if not response:\n        response = \"ERR unknown command\"\n";

#[test]
fn a_string_the_test_got_is_named_where_the_code_writes_it() {
    let told = |p: &str, r: &str| red(&[file(p, SAID)], &Applied::default(), "", r, None);
    let note = told("src/l.py", "E      AssertionError: assert 'ERR unknown command' == ''\n");
    for (n, q, under) in
        [(4, '\'', "elif command == 'NO':"), (8, '\'', "else:"), (11, '"', "if not response:")]
    {
        let said = format!(
            "In src/l.py, line {n}, `response = {q}ERR unknown command{q}` gives 'ERR \
            unknown command', what the test got where it wanted ''; it sits under `{under}`, so"
        );
        assert!(note.contains(&said), "{said} {note}");
    }
    assert_eq!(note.matches("what the test got").count(), 3, "{note}");
    assert!(told("src/l.py", "E   assert 'ERR unknown command' == 'x'\n").contains("line 11"));
    for (p, r) in
        [("src/l.js", "E  assert 'ERR unknown command' == ''"), ("src/l.py", "E assert 'x' == ''")]
    {
        assert!(!told(p, r).contains("what the test got"), "{p} {r}");
    }
    assert!(!told("src/l.py", " E assert 'ERR unknown command' == ''").contains("what the test"));
}
