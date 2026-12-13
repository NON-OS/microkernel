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

//! A function of a written file that a hung test called and that was still
//! running is named with its line; a frame not called by a test, one that
//! reads, a file of tests and a traceback say nothing.

use agent_forge::forge::{red, Applied};
use agent_forge::tree::Change;

fn file(path: &str, text: &str) -> Change {
    Change { path: path.into(), before: None, after: Some(text.as_bytes().to_vec()) }
}

fn told(changes: &[Change], report: &str) -> String {
    red(changes, &Applied::default(), "", report, None)
}

/// What 46-counter-service wrote in its third attempt, cut short.
const SERVER: &str = "def start_server(port=0):\n    stop = threading.Event()\n    \
                      while not stop.is_set():\n        threading.Event().wait(0.1)\n    \
                      return port, stop.set\n";

/// The threads its sealed test left when it ran out of time.
const HUNG: &str = "Timeout (0:00:20)!\nThread 0x? (most recent call first):\n  \
                    File \"/usr/local/lib/python3.13/threading.py\", line 363 in wait\n  \
                    File \"/tmp/wt/src/counters/server.py\", line 4 in start_server\n  \
                    File \"/tmp/wt/tests/sealed/test_counter_service.py\", line 13 in srv\n";

const NOTE: &str = "The test hung in its call to start_server \
                    (tests/sealed/test_counter_service.py, line 13): start_server never \
                    returned, and was still at src/counters/server.py, line 4: \
                    `threading.Event().wait(0.1)`. start_server must return to the test: run \
                    what goes on in a thread it starts, and return.";

#[test]
fn a_call_of_a_test_that_never_returned_is_named() {
    let wrote = [file("src/counters/server.py", SERVER)];
    let said = told(&wrote, &format!("{HUNG}{HUNG}"));
    assert_eq!(said.matches(NOTE).count(), 1, "{said}");
    assert!(told(&wrote, HUNG).contains(NOTE), "a test frame on the last line");
}

#[test]
fn a_frame_no_test_called_one_that_reads_a_test_or_a_traceback_say_nothing() {
    let wrote = [file("src/counters/server.py", SERVER)];
    let inner = HUNG.replace("/tmp/wt/tests/sealed/", "/tmp/wt/src/counters/");
    assert!(!told(&wrote, &inner).contains("The test hung"), "no test called it");
    let reads = SERVER.replace("threading.Event().wait(0.1)", "line = f.readline()");
    let said = told(&[file("src/counters/server.py", &reads)], HUNG);
    assert!(!said.contains("The test hung in its call"), "a read waits for a reply: {said}");
    let test = [file("tests/counters/server.py", SERVER)];
    let mine = HUNG.replace("/tmp/wt/src/counters/", "/tmp/wt/tests/counters/");
    assert!(!told(&test, &mine).contains("The test hung"), "a file of tests");
    let traced = HUNG.replace("line 4 in start_server", "line 4, in start_server");
    assert!(!told(&wrote, &traced).contains("The test hung"), "a traceback");
}
