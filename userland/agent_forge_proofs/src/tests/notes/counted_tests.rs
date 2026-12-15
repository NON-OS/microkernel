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

//! A return that gives another number of values than the test unpacks is
//! named; a matching count, a single value, a nested def and another
//! error say nothing.

use agent_forge::forge::{red, Applied};
use agent_forge::tree::Change;

fn told(text: &str, report: &str) -> String {
    let c = Change {
        path: "src/shorty/server.py".into(),
        before: None,
        after: Some(text.as_bytes().to_vec()),
    };
    red(&[c], &Applied::default(), "", report, None)
}

const SERVER: &str = "def start_server(port=0):\n    if port < 0:\n        \
    return (None, None, None)\n\n    return port, stop, thread\n";

const REPORT: &str = ">       port, stop = start_server(0)\n\
    E       ValueError: too many values to unpack (expected 2)\n";

#[test]
fn names_each_return_with_another_count() {
    let said = told(SERVER, REPORT);
    let want = "In src/shorty/server.py, line 5, `return port, stop, thread` gives 3 values, \
                and the test unpacks 2: `port, stop = start_server(0)`.";
    assert!(said.contains(want), "{said}");
    assert!(said.contains("line 3, `return (None, None, None)` gives 3 values"), "{said}");
    let few = REPORT.replace(
        "too many values to unpack (expected 2)",
        "not enough values \
        to unpack (expected 4, got 3)",
    );
    assert!(told(SERVER, &few).contains("gives 3 values, and the test unpacks 4"));
}

#[test]
fn counts_values_outside_brackets_and_strings() {
    for ret in ["f(a, b), 'x,y', {3: [1, 2]}", "(a, (b, c), d,)", "a, b, c,"] {
        let text = format!("def start_server():\n    return {ret}\n");
        assert!(told(&text, REPORT).contains("gives 3 values"), "{ret}");
    }
}

#[test]
fn a_matching_count_a_single_value_or_a_nested_def_says_nothing() {
    for text in [
        "def start_server():\n    return port, stop\n",
        "def start_server():\n    return make()\n",
        "def start_server():\n    return (a)(b, c, d)\n",
        "def start_server():\n    def stop():\n        return a, b, c\n    return p, stop\n",
        "def other():\n    return a, b, c\n",
        "def start_server():\n    x = 1\nreturn a, b, c\n",
    ] {
        assert!(!told(text, REPORT).contains("values, and the test"), "{text}");
    }
    let other = REPORT.replace("ValueError: too many values to unpack (expected 2)", "KeyError");
    assert!(!told(SERVER, &other).contains("values, and the test"));
}
