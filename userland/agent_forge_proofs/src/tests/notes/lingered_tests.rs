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

//! A run that passed every test and then ran out of time is told that a
//! thread still runs, with each written thread started with no daemon; a
//! run with a failed test, one that ended, or a thread made a daemon says
//! no such thing.

use agent_forge::forge::{red, Applied};
use agent_forge::tree::Change;

/// What 44-line-server wrote in attempt six of a run, cut down.
const SERVER: &str = "def start_server(port=0):\n    stop_event = threading.Event()\n\n    \
    def serve():\n        while not stop_event.is_set():\n            \
    conn, addr = server.accept()\n            \
    threading.Thread(target=handle_client, args=(conn, addr)).start()\n\n    \
    thread = threading.Thread(target=serve)\n    thread.start()\n    \
    # threading.Thread(target=old)\n    \
    kept = threading.Thread(target=log, daemon=True)\n    \
    return port, lambda: stop_event.set()\n";

/// Its report, cut down.
const REPORT: &str = "tests/sealed/test_line_server.py::test_concurrent_clients PASSED [100%]\n\n\
    ============================== 5 passed ===============================\n\n\
    [the test ran out of time]\n";

fn told(text: &str, report: &str) -> String {
    let after = Some(text.as_bytes().to_vec());
    let change = Change { path: "src/linesrv/server.py".into(), before: None, after };
    red(&[change], &Applied::default(), "", report, None)
}

#[test]
fn a_run_that_passed_and_did_not_end_names_each_thread_with_no_daemon() {
    let said = told(SERVER, REPORT);
    assert!(said.contains("Every test passed, and the run still did not end"), "{said}");
    let inner = "In src/linesrv/server.py, line 7, `threading.Thread(target=handle_client, \
                 args=(conn, addr)).start()` starts no daemon.";
    let outer = "line 9, `thread = threading.Thread(target=serve)` starts no daemon.";
    assert!(said.contains(inner) && said.contains(outer), "{said}");
    assert_eq!(said.matches("starts no daemon").count(), 2, "{said}");
    let timed = told(SERVER, &REPORT.replace("5 passed ===", "5 passed in 0.31s ==="));
    assert!(timed.contains("run still did not end"), "{timed}");
    let made = told(&SERVER.replace("thread.start()", "thread.daemon = True"), REPORT);
    assert_eq!(made.matches("starts no daemon").count(), 1, "{made}");
}

#[test]
fn a_failed_test_or_a_run_that_ended_says_nothing() {
    for report in [
        REPORT.replace("5 passed", "1 failed, 4 passed"),
        REPORT.replace("[the test ran out of time]", ""),
        REPORT.replace("5 passed", "5 passed, 1 error"),
        REPORT.replace("5 passed", "1 failed").replace("\n\n[", "\nself-check passed\n["),
    ] {
        assert!(!told(SERVER, &report).contains("did not end"), "{report}");
    }
}
