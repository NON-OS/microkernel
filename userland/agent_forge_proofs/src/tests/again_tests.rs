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

/// A pytest report of a tool run as a process that failed with `error` on
/// the line of code `code`, its stderr quoted on one line.
fn ran(code: &str, error: &str) -> String {
    format!(
        "FAILED tests/sealed/test_todo.py\nE       assert (1 == 0)\n\
         E        +  where 1 = CompletedProcess(args=['python3', '-m', 'todo'], returncode=1, \
         stdout='', stderr='Traceback (most recent call last):\\n  File \"/tmp/wt/src/todo.py\", \
         line 16, in add\\n    {code}\\n        ~~~~^~~\\n{error}\\n').returncode\n"
    )
}

#[test]
fn a_tool_failing_with_the_same_error_from_new_code_is_named() {
    let error = "TypeError: can only concatenate str (not \"int\") to str";
    let told = format!("The tests failed:\n{}", ran("n = max(t) + 1", error));
    let second = ran("n = max(t, default=0) + 1 if t else 1", error);
    assert!(again(Some(&told), &second).contains("same error"));
    let other = ran("n = max(t) + 1", "KeyError: 1");
    assert_eq!(again(Some(&told), &other), "", "a new error from the tool is new");
}

#[test]
fn an_error_naming_an_object_at_another_address_is_the_same() {
    let at = |a: &str| {
        format!(
            "FAILED tests/sealed/test_kv.py\nE       AssertionError: assert 10 is None\n\
             E        +    where get = <kv.Store object at {a}>.get\n"
        )
    };
    let told = format!("The tests failed:\n{}", at("0x7f22a21bbed0"));
    assert!(again(Some(&told), &at("0x7f8165587ed0")).contains("same error"));
    let small = |n: &str| format!("FAILED t.py\nE       AssertionError: assert {n} == 0\n");
    let told = format!("The tests failed:\n{}", small("0x10"));
    assert_eq!(again(Some(&told), &small("0x20")), "", "a short hex number is not an address");
}
