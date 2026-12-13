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
//! does not wake it.

use agent_forge::forge::{red, Applied};
use agent_forge::tree::Change;

use super::build_tests::tested;

#[test]
fn a_python_failure_shows_the_whole_diff() {
    let text = "def test_list():\n    assert list(range(30)) == list(range(29)) + [99]\n";
    let (o, _) = tested("test_list.py", text);
    assert!(!o.passed, "{}", o.output);
    assert!(!o.output.contains("Use -v to get more diff"), "{}", o.output);
    assert!(o.output.contains("Full diff"), "{}", o.output);
}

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
