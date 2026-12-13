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
//! A test that hung in the function it called to start a server, on a
//! written line that waits in accept or serve_forever, is told that the
//! function never returned; a line that reads, a loop called from no test
//! and a report with no dump say nothing.

use agent_forge::forge::{red, Applied};
use agent_forge::tree::Change;

fn file(path: &str, text: &str) -> Change {
    Change { path: path.into(), before: None, after: Some(text.as_bytes().to_vec()) }
}

/// What 44-line-server wrote in attempt six, cut to the lines that matter.
const SERVER: &str = "def start_server(port=0):\n    s = socket.socket()\n    \
    s.listen(5)\n    while True:\n        c, addr = s.accept()\n        \
    threading.Thread(target=handle, args=(c,)).start()\n    return port, s.close\n";

/// The dump of its hung test, as pytest-timeout wrote it.
const DUMP: &str = "Thread 0x? (most recent call first):\n  \
    File \"/usr/local/lib/python3.13/socket.py\", line 295 in accept\n  \
    File \"/tmp/wt/src/linesrv/server.py\", line 5 in start_server\n  \
    File \"/tmp/wt/tests/sealed/test_line_server.py\", line 11 in port\n";

fn told(text: &str, report: &str) -> String {
    red(&[file("src/linesrv/server.py", text)], &Applied::default(), "", report, None)
}

#[test]
fn a_server_loop_the_test_waits_in_is_named() {
    let said = "The test hung in its call to start_server (tests/sealed/test_line_server.py, \
                line 11): start_server never returned, and was still at \
                src/linesrv/server.py, line 5: `c, addr = s.accept()`.";
    assert!(told(SERVER, DUMP).contains(said), "{}", told(SERVER, DUMP));
    let forever = SERVER.replace("c, addr = s.accept()", "srv.serve_forever()");
    assert!(told(&forever, DUMP).contains("line 5: `srv.serve_forever()`."));
    assert!(!told(SERVER, DUMP).contains("does not wake an accept()"), "no join is held");
}

#[test]
fn a_read_a_loop_no_test_called_or_no_dump_says_nothing() {
    let read = SERVER.replace("c, addr = s.accept()", "c = s.recv(1)");
    let untested = DUMP.replace("/tmp/wt/tests/sealed/", "/tmp/wt/src/linesrv/");
    for (text, report) in [(read.as_str(), DUMP), (SERVER, &untested), (SERVER, "")] {
        assert!(!told(text, report).contains("The test hung in"), "{text}{report}");
    }
}

/// What 46-counter-service wrote in attempt five, cut to the lines that
/// matter, and the dump of its teardown.
const STOP: &str = "def start_server(port=0):\n    server = Server(('', port), H)\n    \
    thread = threading.Thread(target=server.serve_forever)\n    thread.start()\n    \
    return server.server_address[1], lambda: thread.join()\n";
const TEARDOWN: &str = "Thread 0x? (most recent call first):\n  \
    File \"/usr/local/lib/python3.13/selectors.py\", line 398 in select\n\n\
    Thread 0x? (most recent call first):\n  \
    File \"/usr/local/lib/python3.13/threading.py\", line 1095 in join\n  \
    File \"/tmp/wt/src/linesrv/server.py\", line 5 in <lambda>\n  \
    File \"/tmp/wt/tests/sealed/test_line_server.py\", line 17 in srv\n";

#[test]
fn a_stop_that_joins_a_serving_thread_is_told_to_shut_down_first() {
    let shut = "It waits for the thread that runs serve_forever, which ends only once \
                server.shutdown() is called: call server.shutdown(), then \
                server.server_close(), and join the thread after them.";
    assert!(told(STOP, TEARDOWN).contains(shut), "{}", told(STOP, TEARDOWN));
    let named =
        TEARDOWN.replace("selectors.py\", line 398 in select", "x.py\", line 1 in serve_forever");
    assert!(told(STOP, &named).contains(shut), "serve_forever named");
    for (text, report) in [
        (STOP.replace("thread.join()", "thread.wait()"), TEARDOWN.to_string()),
        (STOP.to_string(), TEARDOWN.replace("selectors.py", "other.py")),
        (STOP.to_string(), TEARDOWN.replace("in select", "in poll")),
    ] {
        assert!(!told(&text, &report).contains(shut), "{report}");
    }
}
