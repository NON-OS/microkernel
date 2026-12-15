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

//! A test that timed out at an assertion on an answer names the request it
//! sent last and the answer it wanted; a report with no timeout, with no
//! send before the assertion in that test, or with no assertion on an
//! answer says nothing.

use agent_forge::forge::{red, Applied};

/// What 50-pubsub was told in attempt six of a run, cut down.
const REPORT: &str =
    "    def test_raw_protocol(port):\n        a, b = Raw(port), Raw(port)\n        \
    a.send(\"SUB news\")\n        assert a.line() == \"OK\\n\"\n        \
    b.send(\"PUB sports goal\")\n>       assert b.line() == \"OK 0\\n\"\n               ^^^^^^^^\n\
    tests/sealed/test_pubsub.py:58: \n>           return self._sock.recv_into(b)\n\
    E           TimeoutError: timed out\n";

fn told(report: &str) -> String {
    red(&[], &Applied::default(), "", report, None)
}

#[test]
fn the_request_never_answered_is_named_with_the_answer_wanted() {
    let said = told(REPORT);
    let want = "The test sent \"PUB sports goal\" and waited for the answer \"OK 0\\n\", and no \
                line came before its timeout";
    assert!(said.contains(want), "{said}");
    let all = told(&REPORT.replace("b.send(\"PUB", "b.s.sendall(\"PUB"));
    assert!(all.contains("The test sent \"PUB sports goal\""), "{all}");
    let bare = REPORT.replace(">       assert", "        b.send()\n>       assert");
    assert!(told(&bare).contains("The test sent \"PUB sports goal\""), "{bare}");
}

#[test]
fn no_timeout_no_send_in_the_test_or_no_assertion_says_nothing() {
    let before = REPORT.replace("    def test_raw_protocol(port):\n", "").replacen(
        "        a, b = Raw(port), Raw(port)\n",
        "        a.send(\"X\")\n    def test_raw_protocol(port):\n",
        1,
    );
    let unsent = before.replace("        a.send(\"SUB news\")\n", "").replace("b.send(", "b.put(");
    for report in [
        REPORT.replace("TimeoutError", "ValueError"),
        unsent,
        REPORT.replace(">       assert b.line() == \"OK 0\\n\"", ">       b.line()"),
    ] {
        assert!(!told(&report).contains("no line came"), "{report}");
    }
}
