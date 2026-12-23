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

//! The matcher: `*`, `?`, brackets, classes, escapes and the hidden rule.

use nonos_shell::glob::{has_meta, literal, matches};

fn m(pattern: &str, name: &str) -> bool {
    matches(pattern.as_bytes(), name.as_bytes())
}

#[test]
fn star_matches_any_run_and_none() {
    assert!(m("*", "a"));
    assert!(m("*.rs", "main.rs"));
    assert!(m("*.rs", ".rs") == false, "a hidden name needs a leading dot");
    assert!(m("a*", "a"));
    assert!(m("a*b*c", "aXbYc"));
    assert!(m("a*b*c", "abbbc"));
    assert!(!m("a*b*c", "abcb"));
    assert!(!m("*.rs", "main.rsx"));
}

#[test]
fn question_mark_matches_one_byte() {
    assert!(m("?.rs", "a.rs"));
    assert!(!m("?.rs", "ab.rs"));
    assert!(!m("?", ""));
}

#[test]
fn brackets_match_members_ranges_and_negations() {
    assert!(m("[abc].rs", "b.rs"));
    assert!(!m("[abc].rs", "d.rs"));
    assert!(m("[a-c]", "b"));
    assert!(!m("[a-c]", "d"));
    assert!(m("[!a-c]", "d"));
    assert!(m("[^a-c]", "d"));
    assert!(!m("[!a-c]", "a"));
    assert!(m("[]x]", "]"), "a ] first in the brackets is a member");
    assert!(m("[!]]", "a"));
    assert!(m("[a-]", "-"), "a - last is a member");
    assert!(m("[\\]]", "]"));
}

#[test]
fn an_unclosed_bracket_is_a_literal() {
    assert!(m("x[1", "x[1"));
    assert!(!has_meta(b"x[1"));
    assert_eq!(literal(b"x[1").as_deref(), Some(&b"x[1"[..]));
}

#[test]
fn the_posix_classes_match_in_the_c_locale() {
    assert!(m("[[:digit:]]", "7"));
    assert!(!m("[[:digit:]]", "a"));
    assert!(m("[[:alpha:][:digit:]]x", "9x"));
    assert!(m("[![:upper:]]", "a"));
    assert!(!m("[![:upper:]]", "A"));
    assert!(m("[[:space:]]", "\u{b}"));
    assert!(m("[[:xdigit:]]", "f"));
    assert!(m("[[:punct:]]", "-"));
    assert!(m("[[:bogus:]]", "b]"), "an unknown class reads as members");
}

#[test]
fn an_escaped_byte_is_literal() {
    assert!(m("a\\*", "a*"));
    assert!(!m("a\\*", "ab"));
    assert!(!has_meta(b"a\\*\\?\\["));
    assert_eq!(literal(b"a\\*").as_deref(), Some(&b"a*"[..]));
    assert!(m("x\\", "x\\"), "a lone backslash at the end is itself");
}

#[test]
fn hidden_names_match_only_a_leading_dot() {
    assert!(!m("*", ".hidden"));
    assert!(!m("?hidden", ".hidden"));
    assert!(!m("[.]hidden", ".hidden"));
    assert!(m(".*", ".hidden"));
    assert!(m(".h*", ".hidden"));
    assert!(m("a.*", "a.b"), "a dot past the start is any byte");
}

/// Going back to the last `*` alone keeps a pattern of many stars linear
/// in the name rather than a search that doubles with each one.
#[test]
fn many_stars_over_a_long_name_end_at_once() {
    let name = "a".repeat(4000);
    let pattern = "*a".repeat(30) + "b";
    let started = std::time::Instant::now();
    assert!(!m(&pattern, &name));
    assert!(started.elapsed().as_secs() < 2);
}
