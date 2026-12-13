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

//! An error that prints a dict or a set is the same error whatever order
//! its items come out in, nested ones too; another value is a new error,
//! and a brace that is never closed is read as text. The full diff pytest
//! writes under an assertion, its keys in the order they print, is not read.

use agent_forge::forge::again;

/// The error 32-dijkstra failed attempts two to six with, its first dict in
/// the order `keys` gives.
fn said(keys: &str) -> String {
    format!(
        "FAILED tests/sealed/test_dijkstra.py\n\
         E       AssertionError: assert {{{keys}}} == {{'a': 0, 'c': 1, 'b': 3, 'd': 4}}\n"
    )
}

fn same(told: &str, report: &str) -> bool {
    again(Some(&format!("The tests failed:\n{told}")), report).contains("same error")
}

#[test]
fn a_dict_printed_in_another_order_is_the_same_error() {
    let told = said("'d': 4, 'b': 3, 'e': inf, 'a': 0, 'c': 1");
    assert!(same(&told, &said("'a': 0, 'c': 1, 'e': inf, 'd': 4, 'b': 3")));
    assert!(!same(&told, &said("'a': 0, 'c': 1, 'e': 9, 'd': 4, 'b': 3")), "another value");
    let nested = |k: &str| format!("E   AssertionError: assert {{'g': {{{k}}}, 'h': 1}} == {{}}\n");
    assert!(same(&nested("'x': 1, 'y': 2"), &nested("'y': 2, 'x': 1")));
    assert!(!same(&nested("'x': 1, 'y': 2"), &nested("'y': 1, 'x': 2")));
}

#[test]
fn a_brace_never_closed_is_read_as_text() {
    let open = |k: &str| format!("E   ValueError: bad format {{{k}\n");
    assert!(!same(&open("a, b"), &open("b, a")), "what an open brace holds keeps its order");
    let after = |k: &str| format!("E   ValueError: {{ {{{k}}}\n");
    assert!(same(&after("'b': 2, 'a': 1"), &after("'a': 1, 'b': 2")), "a dict after it is ordered");
    let before = |k: &str| format!("E   ValueError: {{{k}{{'c': 3}}\n");
    assert!(!same(&before("a, b"), &before("b, a")), "text before a nested brace keeps its order");
}

/// An assertion of 32-dijkstra with the full diff pytest wrote under it:
/// the keys of the first dict in the order `keys` gives, and the lines of
/// the diff, `+` for a line of the first dict and `-` for one of the second.
fn diffed(keys: &str, lines: &[&str]) -> String {
    let lines: String = lines.iter().map(|l| format!("E         {l}\n")).collect();
    format!("{}E         Full diff:\nE           {{\n{lines}E           }}\n", said(keys))
}

#[test]
fn the_full_diff_under_an_assertion_is_not_read() {
    let told = diffed(
        "'a': 0, 'e': inf, 'd': 4, 'b': 3, 'c': 1",
        &["      'a': 0,", "+     'e': inf,", "+     'd': 4,", "+     'b': 3,", "      'c': 1,"],
    );
    let moved = diffed(
        "'c': 1, 'e': inf, 'd': 4, 'b': 3, 'a': 0",
        &["+     'c': 1,", "+     'e': inf,", "      'a': 0,", "-     'c': 1,", "-     'b': 3,"],
    );
    assert!(same(&told, &moved), "the attempts two and three of 32-dijkstra in a later run");
    let after = format!("{moved}tests/t.py:9: AssertionError\nE   assert 2 == 3\n");
    assert!(!same(&told, &after), "an error after the diff is read");
}
