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
//! A failing pytest test is reported with its whole assertion diff, so the
//! next coder reads every value that differed, not the first and a note to
//! run again with -v; one that fails and then hangs in a teardown is
//! reported with its failure and the threads where it hung. A stop held at
//! the join of a thread blocked in accept() is told that closing the socket
//! does not wake it. A handler that sets data on self after the __init__
//! of its base is told the request was answered before it.

use agent_forge::forge::{red, Applied};
use agent_forge::tree::Change;

use super::build_tests::tested;

fn file(path: &str, text: &str) -> Change {
    Change { path: path.into(), before: None, after: Some(text.as_bytes().to_vec()) }
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn a_python_failure_shows_the_whole_diff() {
    let text = "def test_list():\n    assert list(range(30)) == list(range(29)) + [99]\n";
    let (o, _) = tested("test_list.py", text);
    assert!(!o.passed, "{}", o.output);
    assert!(!o.output.contains("Use -v to get more diff"), "{}", o.output);
    assert!(o.output.contains("Full diff"), "{}", o.output);
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn a_failed_test_that_hangs_in_teardown_shows_its_failure_and_where_it_hung() {
    let text = "import threading\nimport pytest\n\n@pytest.fixture\ndef port():\n    yield 1\n    \
                threading.Event().wait()\n\ndef test_left(port):\n    assert 1 + 1 == 3\n";
    let (o, _) = tested("test_hang.py", text);
    assert!(!o.passed, "{}", o.output);
    assert!(o.output.contains("assert (1 + 1) == 3"), "the failure: {}", o.output);
    assert!(o.output.contains("ran past 20 seconds"), "{}", o.output);
    assert!(o.output.contains("test_hang.py\", line 7 in port"), "where: {}", o.output);
    assert!(o.ms < 60_000, "it ends at the bound, not when the box runs out of time: {}", o.ms);
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn a_teardown_that_ends_in_time_bounds_nothing_after_it() {
    let text = "import time\nimport pytest\n\n@pytest.fixture\ndef port():\n    yield 1\n\n\
                def test_first(port):\n    pass\n\ndef test_long():\n    time.sleep(22)\n";
    let (o, _) = tested("test_long.py", text);
    assert!(o.passed && !o.output.contains("ran past"), "{}", o.output);
}

/// What 47-calc-rpc wrote in its first attempt, cut short, and the threads
/// its sealed test left when the teardown hung.
const STOP: &str = "    def serve():\n        while not stop_event.is_set():\n            \
                    conn, addr = server_socket.accept()\n    def stop():\n        \
                    server_socket.close()\n        server_thread.join()\n";
const JOINED: &str = "Thread 0x? (most recent call first):\n  File \"/usr/lib/socket.py\", line \
    295 in accept\n  File \"/tmp/wt/src/calcrpc/server.py\", line 3 in serve\n\
    Thread 0x? (most recent call first):\n  File \"/usr/lib/threading.py\", line 1095 in \
    join\n  File \"/tmp/wt/src/calcrpc/server.py\", line 6 in stop\n  File \
    \"/tmp/wt/tests/sealed/test_calc_rpc.py\", line 16 in port\n";

#[test]
fn a_stop_held_at_the_join_of_a_thread_in_accept_is_told_why() {
    let told = |text: &str, report: &str| {
        let wrote = [Change {
            path: "src/calcrpc/server.py".into(),
            before: None,
            after: Some(text.into()),
        }];
        red(&wrote, &Applied::default(), "", report, None)
    };
    let why = "`server_thread.join()`. stop must return to the test: run what goes on in a \
               thread it starts, and return. It waits for a thread still blocked in accept()";
    assert!(told(STOP, JOINED).contains(why), "{}", told(STOP, JOINED));
    let plain = told(STOP, &JOINED.replace(" in accept", " in wait"));
    assert!(plain.contains("and return.\n") && !plain.contains("blocked in accept"), "{plain}");
    let slept = told(&STOP.replace(".join()", ".sleep()"), JOINED);
    assert!(slept.contains("and return.\n") && !slept.contains("blocked in accept"), "{slept}");
}

/// What 41-kv-store wrote in attempt six of a later run, cut to the class,
/// with a method and a class after it that set data and say nothing.
const LATE: &str = "class KVHandler(SimpleHTTPRequestHandler):\n    def __init__(self, *a, **k):\n\
    \x20       super().__init__(*a, **k)\n        self.n == 1\n        self.kv = self.server.kv\n\
    \x20       self.hits = 0\n    def do_PUT(self):\n        self.sent = 1\nclass S:\n\
    \x20   def __init__(self):\n        super().__init__()\n        self.kv = 2\n";

#[test]
fn a_handler_that_sets_data_after_its_base_is_told_the_request_was_answered() {
    let told = |p: &str, t: &str| red(&[file(p, t)], &Applied::default(), "", "", None);
    let note = told("src/kvstore/server.py", LATE);
    let said = "\nIn src/kvstore/server.py, line 5: the __init__ of KVHandler sets self.kv after \
                the __init__ of its base, which reads and answers the whole request before it \
                returns: do_GET and the like have run by then and found no self.kv. Set no \
                data on self in __init__: set server.kv = ... once where the server is made, \
                and read self.server.kv in do_GET and the like.\n";
    assert!(note.contains(said), "{note}");
    assert_eq!(note.matches("after the __init__ of its base").count(), 1, "{note}");
    let base = "class A(BaseHTTPRequestHandler):\n    def __init__(self, *a):\n        super().__init__(*a)\n";
    let before = base.to_string() + &LATE.replacen("        super().__init__(*a, **k)\n", "", 1);
    assert!(!told("src/kvstore/server.py", &before).contains("after the __init__"), "no base");
    assert!(!told("src/kvstore/server.js", LATE).contains("after the __init__"), "not Python");
}
