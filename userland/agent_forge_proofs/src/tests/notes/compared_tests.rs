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

//! Each test of a part of a split path against a quoted string, or of the
//! length of the parts against a number, is named with what it gives for
//! the path the failed test asked for; an index past the end, an index of
//! another name, or a test against no string or number is not.

use agent_forge::forge::{red, Applied};
use agent_forge::tree::Change;

/// The report of a route answered 404, cut down.
const REPORT: &str = ">       assert raw(port, \"POST\", \"/counters/hits/incr\") == (200, {})\n\
    E       assert (404, {}) == (200, {})\n";

fn told(tests: &str) -> String {
    let text = format!(
        "class H(BaseHTTPRequestHandler):\n    def do_POST(self):\n        \
         parts = self.path.split('/')\n        if {tests}:\n            return\n"
    );
    let after = Some(text.as_bytes().to_vec());
    let change = Change { path: "src/counters/server.py".into(), before: None, after };
    red(&[change], &Applied::default(), "", REPORT, None)
}

#[test]
fn each_test_of_a_part_or_the_length_is_named_with_what_it_gives() {
    let cases = [
        ("parts[1] == \"counters\"", "`parts[1] == \"counters\"` is True"),
        ("parts[-1]=='hits'", "`parts[-1] == 'hits'` is False, as 'hits' is parts[2]"),
        ("parts[1] == 'zzz'", "`parts[1] == 'zzz'` is False"),
        ("parts[1] != \"incr\"", "`parts[1] != \"incr\"` is True, as \"incr\" is parts[3]"),
        ("len(parts) == 4", "`len(parts) == 4` is True"),
        ("len(parts) < 4", "`len(parts) < 4` is False"),
        ("len(parts) <= 4", "`len(parts) <= 4` is True"),
        ("len(parts) > 4", "`len(parts) > 4` is False"),
        ("len(parts) >= 4", "`len(parts) >= 4` is True"),
        ("parts[2] != 'hits'", "`parts[2] != 'hits'` is False"),
        ("len(parts)!=3", "`len(parts) != 3` is True"),
    ];
    for (tests, want) in cases {
        let said = told(tests);
        assert!(said.contains(&format!(" So {want}.")), "{tests}: {said}");
    }
}

#[test]
fn a_test_past_the_end_of_another_name_or_of_no_literal_is_not_named() {
    for tests in [
        "parts[9] == 'x'",
        "xparts[1] == 'counters'",
        "self.parts[1] == 'counters'",
        "parts[1] == name",
        "parts[1] == route.strip('/')",
        "parts[i] == 'x'",
        "len(parts) == n",
        "len(parts) in (3, 4)",
        "parts[1] is 'x'",
        "parts[1] == 'open",
    ] {
        assert!(!told(tests).contains(" So `"), "{tests}: {}", told(tests));
    }
}
