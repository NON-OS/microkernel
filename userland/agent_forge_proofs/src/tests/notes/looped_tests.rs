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

//! A status a test did not want, checked in a loop of the test, is named
//! with the value of the loop it failed at; a check in no loop, or a loop
//! name pytest printed no value for, adds nothing.

use agent_forge::forge::{red, Applied};
use agent_forge::tree::Change;

/// What 45-message-board wrote in attempt six of a run, cut down.
const SERVER: &str =
    "class MessageHandler(BaseHTTPRequestHandler):\n    def do_POST(self):\n        \
    if ok:\n            self.send_response(201)\n        else:\n            \
    self.send_response(400)\n";

/// Its report, cut down.
const REPORT: &str = "    def test_validation(srv):\n        port, base = srv\n        \
    for bad in ({}, {\"author\": \"a\"}, {\"author\": \"a\", \"text\": 3}):\n\
    >           assert raw(port, \"POST\", \"/messages\", bad)[0] == 400\n\
    E           assert 201 == 400\n\nbad        = {'author': 'a', 'text': 3}\n\
    base       = 'http://127.0.0.1:41827'\n\n\
    127.0.0.1 - - [15/Dec/2026 09:31:28] \"POST /messages HTTP/1.1\" 201 -\n";

fn told(report: &str) -> String {
    let after = Some(SERVER.as_bytes().to_vec());
    let change = Change { path: "src/board/server.py".into(), before: None, after };
    red(&[change], &Applied::default(), "", report, None)
}

#[test]
fn the_value_of_the_loop_the_check_failed_at_is_named() {
    let said = told(REPORT);
    let want = "the data that branch reads. The test checks it in a loop and failed at bad = \
                {'author': 'a', 'text': 3}; each value before it in the loop passed the same \
                check, so compare this one with them.";
    assert!(said.contains(want), "{said}");
    let pair =
        told(&REPORT.replace("for bad in", "for b, bad in").replace("\nbase ", "\nb = 1\nbase "));
    assert!(pair.contains("failed at b = 1, bad = {'author'"), "{pair}");
}

#[test]
fn a_check_in_no_loop_or_a_name_with_no_value_adds_nothing() {
    let lp = "        for bad in ({}, {\"author\": \"a\"}, {\"author\": \"a\", \"text\": 3}):\n";
    let outside = format!("        for bad in x:\n{}", REPORT.replace(lp, ""));
    let unprinted = REPORT.replace("bad        = {", "worse      = {");
    for report in [outside, unprinted, REPORT.replace("for bad in", "with bad as")] {
        let said = told(&report);
        assert!(said.contains("was answered 201") && !said.contains("in a loop"), "{said}");
    }
}
