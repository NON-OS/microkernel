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

//! A written Python function that returns from inside the with block of a
//! resource a thread it started still uses is named to the next attempt;
//! a with block that starts no thread, a return in a function defined in
//! the block, and files that are not Python say nothing. A socket server
//! that takes each recv as one message is told the stream is read by line,
//! when a test timed out or ran out of time.

use agent_forge::forge::{closed, red, Applied};
use agent_forge::tree::Change;

fn file(path: &str, text: &str) -> Change {
    Change { path: path.into(), before: None, after: Some(text.as_bytes().to_vec()) }
}

/// What 43-url-shortener wrote in its last attempt, cut to the function.
const SHORTENER: &str = "def start_server(port=0):\n    server = Handler\n    \
    with socketserver.ThreadingTCPServer((\"\", port), server) as httpd:\n        \
    server_address = httpd.server_address\n        \
    server_thread = threading.Thread(target=httpd.serve_forever)\n        \
    server_thread.daemon = True\n        server_thread.start()\n        \
    return server_address[1], httpd.shutdown\n";

/// What 41-kv-store wrote: the return hands out a function defined in the
/// block, whose own lines name the server.
const KV: &str = "def start_server(port=0):\n    \
    with socketserver.TCPServer((\"\", port), handler) as httpd:\n        \
    port = httpd.server_address[1]\n        \
    t = threading.Thread(target=httpd.serve_forever)\n        t.start()\n        \
    def stop():\n            httpd.shutdown()\n            return None\n\n        \
    return port, stop\n";

#[test]
fn a_return_from_the_block_of_a_served_resource_is_named() {
    let note = closed(&[file("src/shortener/server.py", SHORTENER)]);
    assert!(note.contains("In src/shortener/server.py, line 8 returns"), "{note}");
    assert!(note.contains("still uses httpd"), "{note}");
    assert_eq!(note.matches("returns from inside").count(), 1);
    let told =
        red(&[file("src/shortener/server.py", SHORTENER)], &Applied::default(), "", "", None);
    assert!(told.contains(&note), "the next attempt is told it: {told}");
}

#[test]
fn the_line_named_is_the_blocks_own_return_not_one_in_a_function_inside() {
    let note = closed(&[file("src/kv/server.py", KV)]);
    assert!(note.contains("line 10 returns"), "{note}");
}

#[test]
fn a_block_that_starts_no_thread_or_returns_from_a_function_inside_is_fine() {
    let read = "def load(p):\n    with open(p) as f:\n        return f.read()\n";
    let inner = "def run():\n    with Pool() as pool:\n        \
        t = threading.Thread(target=pool.go)\n        t.start()\n        t.join()\n        \
        def done():\n            return pool.size\n    return 1\n";
    let other = "def f():\n    with A() as a:\n        Thread(target=a2.go).start()\n        \
        return a\n";
    assert_eq!(closed(&[file("src/a.py", read), file("src/b.py", inner)]), "");
    assert_eq!(closed(&[file("src/c.py", other), file("src/d.sh", SHORTENER)]), "");
}

/// What 47-calc-rpc wrote in attempt six of a later run, cut down.
const RECV: &str = "def handle(conn):\n    # data = conn.recv(9)\n    while True:\n        \
    data = conn.recv(1024).decode().strip()\n        request = json.loads(data)\n";

#[test]
fn a_socket_read_as_one_message_a_recv_is_told_to_read_by_line() {
    let told = |p: &str, t: &str, r: &str| red(&[file(p, t)], &Applied::default(), "", r, None);
    let said = "In src/calcrpc/server.py, line 4, `data = conn.recv(1024).decode().strip()` \
        takes what one recv gave as one message";
    for r in
        ["E   TimeoutError: timed out\n", "E   json.decoder.JSONDecodeError: Extra data: line 2\n"]
    {
        assert!(told("src/calcrpc/server.py", RECV, r).contains(said), "{r}");
    }
    let timed = "E   TimeoutError: timed out\n";
    assert!(!told("src/calcrpc/server.py", RECV, "E   assert 1 == 2\n").contains("one recv"));
    assert!(!told("src/calcrpc/server.js", RECV, timed).contains("one recv"), "not Python");
    for by in ["makefile(", "readline(", "split('\\n'", "split(b'\\n'", "split(\"\\n\""] {
        let read = format!("{RECV}    f = {by}\n");
        assert!(!told("src/calcrpc/server.py", &read, timed).contains("one recv"), "{by}");
    }
    let none = RECV.replace("conn.recv(", "conn.get(");
    assert!(!told("src/calcrpc/server.py", &none, timed).contains("one recv"), "no recv");
}

/// What 44-line-server wrote in attempt four, cut down: the three lines of
/// one packet came back as one echo, and the test then ran out of time.
const LINE: &str = "def handle_client(conn, addr):\n    while True:\n        \
    data = conn.recv(1024)\n        data = data.decode('utf-8').strip()\n";

#[test]
fn a_test_that_ran_out_of_time_names_a_recv_read_as_one_message() {
    let report = "E  AssertionError: assert ['a\\n', 'REV xyz\\r\\n'] == ['a\\n', 'zyx\\n']\n\
        \n[the test ran out of time]\n";
    let told = red(&[file("src/linesrv/server.py", LINE)], &Applied::default(), "", report, None);
    let said = "In src/linesrv/server.py, line 3, `data = conn.recv(1024)` takes what one recv";
    assert!(told.contains(said), "{told}");
}
