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

//! The keys of a dict a test compared that differ from what it expects are
//! named with the call that gave them, whichever side of `==` it is on; a
//! comparison of two literals, a list and a report with no assertion line
//! say nothing.

use agent_forge::forge::{red, Applied};

fn told(report: &str) -> String {
    red(&[], &Applied::default(), "", report, None)
}

/// What the sealed test of 32-dijkstra reported in attempts two to six, cut
/// short.
const SAID: &str = "    def test_distances():\n        g = build()\n\
>       assert distances(g, \"a\") == {\"a\": 0, \"c\": 1, \"b\": 3, \"d\": 4}\n\
E       AssertionError: assert {'d': 4, 'b': 3, 'e': inf, 'a': 0, 'c': 1} == {'a': 0, 'c': 1, \
'b': 3, 'd': 4}\nE         \nE         Common items:\nE         {'a': 0, 'b': 3, 'c': 1, 'd': 4}\n\
E         Left contains 1 more item:\nE         {'e': inf}\nE         \nE         Full diff:\n";

const NOTE: &str = "`distances(g, \"a\")` gives {'e': inf} beside what the test expects, and the \
                    test wants none of them: leave them out of what it returns, as the project \
                    asks.";

#[test]
fn keys_a_call_gave_beyond_those_expected_are_named() {
    let said = told(&format!("{SAID}{SAID}"));
    assert_eq!(said.matches(NOTE).count(), 1, "{said}");
    let lacks = SAID.replace("Left contains", "Right contains");
    let note = "`distances(g, \"a\")` lacks {'e': inf}, which the test expects it to give.";
    assert!(told(&lacks).contains(note), "{}", told(&lacks));
}

#[test]
fn a_call_on_the_right_of_the_comparison_is_the_one_named() {
    let flipped = ">       assert {\"a\": 0} == distances(g, \"a\")\n        \
                   assert {\"q\": 1} == {\"q\": 1}\nE         Left contains 1 more item:\nE         {'z': 1}\n";
    let note = "`distances(g, \"a\")` lacks {'z': 1}, which the test expects it to give.";
    assert!(told(flipped).contains(note), "{}", told(flipped));
    let more = flipped.replace("Left contains", "Right contains");
    assert!(told(&more).contains("`distances(g, \"a\")` gives {'z': 1} beside"), "{}", told(&more));
}

#[test]
fn two_literals_a_list_or_no_assertion_line_say_nothing() {
    let both = ">       assert {\"a\": 0} == {\"a\": 0, \"z\": 1}\n\
                E         Right contains 1 more item:\nE         {'z': 1}\n";
    let list = ">       assert f() == [1]\nE         Left contains one more item: 2\nE   x\n";
    let bare = "E         Left contains 1 more item:\nE         {'z': 1}\n";
    for report in [both, list, bare] {
        assert!(!told(report).contains("the test expects"), "{}", told(report));
    }
}
