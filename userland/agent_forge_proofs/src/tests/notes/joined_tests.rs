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
//! A start function that hands back the join of its serving thread as
//! the stop is named when a test hung joining it while a server served;
//! a join it calls, a name that only holds join, a join it keeps, a hang
//! with no serving thread, one in no test frame, one in a wait or in a
//! join of no thread, and a test file say nothing.

use agent_forge::forge::{red, Applied};
use agent_forge::tree::Change;

fn file(path: &str, text: &str) -> Change {
    Change { path: path.into(), before: None, after: Some(text.as_bytes().to_vec()) }
}

/// What 46-counter-service wrote, cut to the lines that matter.
const SERVER: &str = "def start_server(port=0):\n    \
    server = socketserver.ThreadingTCPServer(('127.0.0.1', port), Handler)\n    \
    thread = threading.Thread(target=server.serve_forever, daemon=True)\n    \
    thread.start()\n    return server.server_address[1], thread.join\n";

/// The thread dump of its hung teardown.
const HUNG: &str = "The teardown of tests/sealed/test_counter_service.py::test_a ran past 20 \
    seconds:\nThread 0x? (most recent call first):\n  \
    File \"/usr/local/lib/python3.13/selectors.py\", line 398 in select\n\
    Thread 0x? (most recent call first):\n  \
    File \"/usr/local/lib/python3.13/threading.py\", line 1095 in join\n  \
    File \"/tmp/wt/tests/sealed/test_counter_service.py\", line 17 in srv\n";

fn told(text: &str, path: &str, report: &str) -> String {
    red(&[file(path, text)], &Applied::default(), "", report, None)
}

#[test]
fn a_join_handed_back_as_the_stop_is_named() {
    let said = told(SERVER, "src/counters/server.py", HUNG);
    let want = "In src/counters/server.py, line 5, `return server.server_address[1], \
                thread.join` hands the test the join of the thread as its stop.";
    assert!(said.contains(want), "{said}");
    assert!(said.contains("calls server.shutdown(), then server.server_close()"), "{said}");
}

#[test]
fn calls_quiet_hangs_and_tests_say_nothing() {
    let called = SERVER.replace("thread.join\n", "lambda: thread.join()\n");
    let unserved = HUNG.replace("selectors.py\", line 398 in select", "x.py\", line 1 in run");
    let untested = HUNG.replace("/tmp/wt/tests/sealed/", "/tmp/wt/src/");
    let waited = HUNG.replace("line 1095 in join", "line 359 in wait");
    let elsewhere = HUNG.replace("threading.py", "pool.py");
    let named = SERVER.replace("thread.join\n", "stop_join\n");
    let kept = SERVER.replace("return server.server_address[1], ", "stop = ");
    for (text, path, report) in [
        (called.as_str(), "src/s.py", HUNG),
        (SERVER, "src/s.py", unserved.as_str()),
        (SERVER, "src/s.py", untested.as_str()),
        (SERVER, "src/s.py", waited.as_str()),
        (SERVER, "src/s.py", elsewhere.as_str()),
        (named.as_str(), "src/s.py", HUNG),
        (kept.as_str(), "src/s.py", HUNG),
        (SERVER, "tests/s.py", HUNG),
        (SERVER, "src/s.txt", HUNG),
    ] {
        assert!(!told(text, path, report).contains("hands the test the join"), "{path}");
    }
}
