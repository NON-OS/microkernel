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

//! A test that hung on a readline of a written file names each written line
//! that sends with no newline; a traceback, a hang elsewhere or in another
//! file whose path ends the same, a send that ends its line and a file of
//! tests say nothing.

use agent_forge::forge::{red, Applied};
use agent_forge::tree::Change;

fn file(path: &str, text: &str) -> Change {
    Change { path: path.into(), before: None, after: Some(text.as_bytes().to_vec()) }
}

fn told(changes: &[Change], report: &str) -> String {
    red(changes, &Applied::default(), "", report, None)
}

/// What 44-line-server wrote in its second attempt, cut short.
const CLIENT: &str = "class LineClient:\n    def request(self, line):\n        \
                      self.sock.sendall(line.encode('utf-8') + b'\\n')\n        \
                      return self.file.readline().decode('utf-8').strip()\n";
const SERVER: &str = "def handle_client(conn, addr):\n    while True:\n        \
                      data = conn.recv(1024).decode('utf-8').strip()\n        \
                      conn.sendall(response.encode('utf-8'))\n";

/// The threads its sealed test left when it ran out of time.
const HUNG: &str = "Timeout (0:00:20)!\nThread 0x? (most recent call first):\n  \
                    File \"/tmp/wt/src/linesrv/server.py\", line 3 in handle_client\n\
                    Thread 0x? (most recent call first):\n  \
                    File \"/usr/local/lib/python3.13/socket.py\", line 723 in readinto\n  \
                    File \"/tmp/wt/src/linesrv/client.py\", line 4 in request\n\
                    [the test ran out of time]\n";

const NOTE: &str = "The test hung at src/linesrv/client.py, line 4: `return \
                    self.file.readline().decode('utf-8').strip()` waits for a newline, and \
                    src/linesrv/server.py, line 4, sends `conn.sendall(response.encode('utf-8'))` \
                    with none, so each side waits for the other. End each line sent with a newline.";

fn wrote() -> Vec<Change> {
    vec![file("src/linesrv/client.py", CLIENT), file("src/linesrv/server.py", SERVER)]
}

#[test]
fn a_reply_sent_bare_to_a_readline_that_hung_is_named() {
    let said = told(&wrote(), HUNG);
    assert_eq!(said.matches(NOTE).count(), 1, "{said}");
    assert!(!said.contains("client.py, line 3, sends"), "a send that ends its line: {said}");
    let mut more = wrote();
    more.push(file("tests/test_mine.py", "s.sendall(b'x')\n"));
    more.push(file("src/linesrv/notes.txt", "conn.send(b'x')\n"));
    let said = told(&more, HUNG);
    assert!(!said.contains("test_mine.py, line") && !said.contains("notes.txt, line"), "{said}");
    let sent = told(&[wrote().remove(0), file("src/linesrv/server.py", "conn.send(b'x')\n")], HUNG);
    assert!(sent.contains("server.py, line 1, sends `conn.send(b'x')`"), "{sent}");
}

#[test]
fn a_traceback_or_a_hang_elsewhere_says_nothing() {
    let traced = HUNG.replace("line 4 in request", "line 4, in request");
    assert!(!told(&wrote(), &traced).contains("The test hung"));
    let elsewhere = HUNG.replace("client.py\", line 4", "client.py\", line 3");
    assert!(!told(&wrote(), &elsewhere).contains("The test hung"));
    let other = [file("srv/client.py", CLIENT), file("src/linesrv/server.py", SERVER)];
    assert!(!told(&other, HUNG).contains("The test hung"), "another file of the same tail");
}
