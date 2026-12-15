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

//! A failed equality of two statuses names the send_response of the status
//! got in the do_ method the server log shows answered it, with the
//! condition that chose it; another method, another status, no log line,
//! numbers that are no statuses and a test file say nothing.

use agent_forge::forge::{red, Applied};
use agent_forge::tree::Change;

fn file(path: &str, text: &str) -> Change {
    Change { path: path.into(), before: None, after: Some(text.as_bytes().to_vec()) }
}

/// What 43-url-shortener wrote in attempt six of a run, cut down.
const SHORT: &str = "class H(BaseHTTPRequestHandler):\n    def do_POST(self):\n        \
    if taken:\n            self.send_response(409)\n        else:\n            \
    self.send_response(201 if code else 200)\n    def do_GET(self):\n        \
    self.send_response(200)\n";

/// The end of what the test said.
const FAILED: &str = "E       assert (200 == 201)\n----- Captured stderr call -----\n\
                      127.0.0.1 - - [14/Dec/2026 23:26:22] \"GET /a HTTP/1.1\" 200 -\n\
                      127.0.0.1 - - [14/Dec/2026 23:26:23] \"POST /shorten HTTP/1.1\" 200 -\n";

fn told(text: &str, path: &str, report: &str) -> String {
    red(&[file(path, text)], &Applied::default(), "", report, None)
}

#[test]
fn the_line_that_sent_the_status_got_is_named_with_its_condition() {
    let said = told(SHORT, "src/shorty/server.py", FAILED);
    let want = "The test wanted 201 for POST /shorten and was answered 200. In \
                src/shorty/server.py, line 6, in do_POST, `self.send_response(201 if code else \
                200)` sends 200 when `code` does not hold. Send 201 where the test wants it.";
    assert!(said.contains(want), "{said}");
    assert_eq!(said.matches("The test wanted").count(), 1, "{said}");
    let held = told(&SHORT.replace("201 if code else 200", "200 if code else 201"), "s.py", FAILED);
    assert!(held.contains("sends 200 when `code` holds."), "{held}");
    let plain = told(&SHORT.replace("201 if code else 200", "200"), "s.py", FAILED);
    let cause = "`self.send_response(200)` sends 200, so the cause is what brought the request \
                 to it: the branch above it or the data that branch reads.";
    assert!(plain.contains(cause) && !plain.contains("Send 201"), "{plain}");
    let neither = told(&SHORT.replace("201 if code else 200", "201 if a else 202"), "s.py", FAILED);
    assert!(!neither.contains("The test wanted"), "{neither}");
}

#[test]
fn a_report_without_both_statuses_and_a_log_line_says_nothing() {
    let other = FAILED.replace("HTTP/1.1\" 200", "HTTP/1.1\" 201");
    let equal = FAILED.replace("(200 == 201)", "(200 == 200)");
    let small = FAILED.replace("(200 == 201)", "(5 == 6)");
    let plain = FAILED.replace("E       ", "");
    let bare = "E       assert (200 == 201)\n";
    for report in [other.as_str(), equal.as_str(), small.as_str(), plain.as_str(), bare] {
        let said = told(SHORT, "src/shorty/server.py", report);
        assert!(!said.contains("The test wanted"), "{report} {said}");
    }
    assert!(!told(SHORT, "tests/test_server.py", FAILED).contains("The test wanted"));
    assert!(!told(SHORT, "src/shorty/server.txt", FAILED).contains("The test wanted"));
}
