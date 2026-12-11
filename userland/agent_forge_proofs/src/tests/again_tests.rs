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

//! A red attempt whose every error the coder was already told of is said to
//! be the same error again; a new error, or a report naming none, adds
//! nothing.

use agent_forge::forge::again;

const NOT_CALLABLE: &str = "FAILED tests/sealed/test_iniconf.py\n\
    E       TypeError: 'list' object is not callable\n\
    tests/sealed/test_iniconf.py:26: TypeError\n1 failed in 0.02s\n";

#[test]
fn the_same_error_twice_is_named_as_such() {
    let told = format!("It wrote: ...\nThe tests failed:\n{NOT_CALLABLE}");
    let again_told = NOT_CALLABLE.replace("0.02s", "0.03s");
    assert!(again(Some(&told), &again_told).contains("same error"));
}

#[test]
fn a_new_error_or_none_adds_nothing() {
    let told = format!("The tests failed:\n{NOT_CALLABLE}");
    let other = "FAILED t.py\nE       AssertionError: assert 1 == 2\n";
    assert_eq!(again(Some(&told), other), "");
    assert_eq!(again(None, NOT_CALLABLE), "", "a first failure is never a repeat");
    let quiet = "FAILED tests/sealed/test_add.sh\n";
    assert_eq!(again(Some(quiet), quiet), "", "a report naming no error says nothing");
    let half = format!("{NOT_CALLABLE}E       KeyError: 'x'\n");
    assert_eq!(again(Some(&told), &half), "", "one new error is enough to say nothing");
}

#[test]
fn the_same_error_raised_at_another_depth_is_still_the_same() {
    // bench9 01-roman-numerals: pytest indents the E line by how deep the
    // error was raised, and the coder moved the raise one call deeper.
    let first = "FAILED tests/sealed/test_roman.py\n\
        E           KeyError: 'A'\n\
        FAILED tests/sealed/test_roman.py::test_from_roman_invalid[ABC] - KeyError: 'A'\n";
    let second = "FAILED tests/sealed/test_roman.py\n\
        E               KeyError: 'A'\n\
        FAILED tests/sealed/test_roman.py::test_from_roman_invalid[ABC] - KeyError: 'A'\n";
    let told = format!("The tests failed:\n{first}");
    assert!(again(Some(&told), second).contains("same error"));
}

#[test]
fn a_node_test_failing_the_same_way_again_is_named() {
    // bench9 19-event-emitter: three red reports, each the same TAP line.
    let tap = "FAILED tests/sealed/test_event_emitter.js\nTAP version 13\n\
        ok 1 - on and emit in order with args\n\
        not ok 2 - unsubscribe function and off\n  ---\n  expected: 1\n  actual: 0\n";
    let told = format!("The tests failed:\n{tap}");
    assert!(again(Some(&told), &tap.replace("ok 1", "ok 1 ")).contains("same error"));
    let other = tap.replace("not ok 2 - unsubscribe function and off", "not ok 3 - once");
    assert_eq!(again(Some(&told), &other), "");
}
