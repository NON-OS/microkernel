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

//! An answer that does not start as the test wants, right after the test
//! sent a line, is named with that line and both answers; not with no
//! line sent in the test, and not for a check of another kind.

use agent_forge::forge::{red, Applied};

/// The report of 50-pubsub, attempt five of a run, cut down.
const REPORT: &str = "    def test_raw_protocol(port):\n        \
    a.send(\"SUB news\")\n        \
    assert a.line().startswith(\"OK\")\n        \
    b.send(\"PUB onlytopic\")\n\
>       assert b.line().startswith(\"ERR\")\n\
E       AssertionError: assert False\n\
E        +  where False = <built-in method startswith of str object at 0x?>('ERR')\n\
E        +    where 'OK 0\\n' = line()\n";

fn told(report: &str) -> String {
    red(&[], &Applied::default(), "", report, None)
}

#[test]
fn an_input_accepted_where_the_test_wants_it_refused_is_named() {
    let note = told(REPORT);
    let want = "The test sent `b.send(\"PUB onlytopic\")` and wanted an answer that starts \
                with ERR, and got 'OK 0\\n'";
    assert!(note.contains(want), "{note}");
    let single = told(&REPORT.replace("startswith(\"ERR\")\n", "startswith('ERR')\n"));
    assert!(single.contains("starts with ERR, and got"), "{single}");
}

#[test]
fn no_line_sent_or_another_check_names_nothing() {
    let unsent = REPORT.replace(".send(", ".push(");
    let other = REPORT.replace(".startswith(\"ERR\")", " == \"ERR\"");
    let def = "    def test_raw_protocol(port):\n";
    let before = REPORT.replace(def, "").replace(">", &format!("{def}>"));
    for report in [unsent, other, before] {
        assert!(!told(&report).contains("wanted an answer that starts"), "{report}");
    }
}
