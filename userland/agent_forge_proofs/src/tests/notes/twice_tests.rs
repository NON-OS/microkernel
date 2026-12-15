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

//! A function defined twice in one class or at the top of a file is named
//! with both lines; a decorated one, a nested one, one in another class or
//! a file that is not Python says nothing.

use agent_forge::forge::{red, Applied};
use agent_forge::tree::Change;

/// What 46-counter-service wrote in attempt six of a run, cut down.
const SERVER: &str = "import json\n\n\
    class CounterHandler(BaseHTTPRequestHandler):\n    def do_POST(self):\n        \
    pass\n\n    def do_GET(self):\n        pass\n\n    # reset\n    def do_POST(self):\n        \
    pass\n\ndef start_server(port=0):\n    pass\n";

fn told(path: &str, text: &str) -> String {
    let after = Some(text.as_bytes().to_vec());
    let change = Change { path: path.into(), before: None, after };
    red(&[change], &Applied::default(), "", "1 failed", None)
}

#[test]
fn a_method_defined_twice_is_named_with_both_lines() {
    let said = told("src/counters/server.py", SERVER);
    let want = "In src/counters/server.py, class CounterHandler defines do_POST() twice, at \
                lines 4 and 11: the second replaces the first, so the first is never \
                called. Keep one do_POST() that does the work of both.";
    assert!(said.contains(want), "{said}");
    assert_eq!(said.matches("twice, at").count(), 1, "{said}");
    let thrice = format!("{SERVER}class B:\n    def do_POST(self):\n        pass\n");
    assert_eq!(told("a.py", &thrice).matches("twice, at").count(), 1);
}

#[test]
fn a_function_defined_twice_at_the_top_is_named() {
    let text = "def parse(s):\n    return 1\n\nasync def parse(s):\n    return 2\n";
    let said = told("src/p.py", text);
    let want = "In src/p.py, parse() is defined twice, at lines 1 and 4: the second";
    assert!(said.contains(want), "{said}");
    let three = format!("{text}def parse(s):\n    return 3\n");
    assert!(told("src/p.py", &three).contains("twice, at lines 4 and 6"));
    let noted =
        "class A:\n    def x(self):\n        pass\n# kept\n    def x(self):\n        pass\n";
    assert!(told("src/a.py", noted).contains("class A defines x() twice, at lines 2 and 5"));
    let dated =
        "@dataclass\nclass A:\n    def x(self):\n        pass\n    def x(self):\n        pass\n";
    assert!(told("src/a.py", dated).contains("class A defines x() twice, at lines 3 and 5"));
}

#[test]
fn a_function_named_again_on_purpose_or_elsewhere_says_nothing() {
    for text in [
        "class A:\n    @property\n    def x(self):\n        pass\n    @x.setter\n    \
         def x(self, v):\n        pass\n",
        "class A:\n    def x(self):\n        pass\n    @(\n        x.setter\n    )\n    \
         def x(self, v):\n        pass\n",
        "def a():\n    def inner():\n        pass\n\ndef b():\n    def inner():\n        pass\n",
        "class A:\n    def run(self):\n        pass\n\nclass B:\n    def run(self):\n        pass\n",
        "class A:\n    def run(self):\n        pass\n\ndef run():\n    pass\n",
        "try:\n    def f():\n        pass\nexcept ImportError:\n    def f():\n        pass\n",
    ] {
        let said = told("src/a.py", text);
        assert!(!said.contains("twice, at"), "{text}\n{said}");
    }
    assert!(!told("src/a.txt", SERVER).contains("twice, at"));
    let removed = Change { path: "src/a.py".into(), before: None, after: None };
    let said = red(&[removed], &Applied::default(), "", "1 failed", None);
    assert!(!said.contains("twice, at"), "{said}");
}
