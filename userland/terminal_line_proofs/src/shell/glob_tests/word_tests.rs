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

//! One word expanded over the stand-in tree.

use nonos_shell::glob::{expand_word, Budget, MAX_LISTED, TOO_MANY_LISTED};

use super::tree::{list, list_in};

fn words(word: &str) -> Vec<String> {
    let mut budget = Budget::default();
    let found = expand_word(word.as_bytes(), &mut list, &mut budget).expect("within bounds");
    found.into_iter().map(|w| String::from_utf8(w).expect("utf-8")).collect()
}

#[test]
fn a_relative_pattern_matches_the_working_directory_sorted() {
    assert_eq!(words("*.rs"), ["a.rs", "b.rs"]);
    assert_eq!(words("?.*"), ["a.rs", "b.rs", "c.txt"]);
}

#[test]
fn an_absolute_pattern_keeps_its_prefix() {
    assert_eq!(words("/toolchains/*"), ["/toolchains/rust"]);
    assert_eq!(words("/toolchains/rust/*"), ["/toolchains/rust/bin", "/toolchains/rust/lib"]);
}

#[test]
fn a_pattern_in_a_middle_component_matches_directories_only() {
    assert_eq!(words("*/bin"), ["docs/bin", "src/bin"]);
    assert_eq!(words("/*/rust"), ["/toolchains/rust"]);
    assert_eq!(words("s*/*.rs"), ["src/lib.rs", "src/main.rs"]);
}

#[test]
fn a_trailing_slash_matches_directories_only() {
    assert_eq!(words("*/"), ["docs/", "src/"]);
}

#[test]
fn a_literal_after_a_pattern_must_be_there() {
    assert_eq!(words("*/main.rs"), ["src/main.rs"]);
    assert!(words("*/nothing").is_empty());
    assert_eq!(words("s*/.."), ["src/.."]);
}

#[test]
fn no_match_and_no_pattern_give_nothing() {
    assert!(words("*.zig").is_empty());
    assert!(words("plain").is_empty());
    assert!(words("a\\*").is_empty());
    assert!(words("/nowhere/*").is_empty());
}

#[test]
fn hidden_names_need_a_leading_dot() {
    assert!(!words("*").contains(&".hidden".to_string()));
    assert_eq!(words(".h*"), [".hidden"]);
}

/// A tree wider than the bound refuses the pattern, so a `*` over a large
/// store never reads without end.
#[test]
fn a_pattern_past_its_entries_is_refused() {
    let wide: Vec<String> = (0..=MAX_LISTED).map(|i| format!("/w/f{i}")).collect();
    let paths: Vec<&str> = wide.iter().map(String::as_str).collect();
    let mut budget = Budget::default();
    let mut lister = |dir: &[u8]| list_in(&paths, dir);
    assert_eq!(expand_word(b"/w/*", &mut lister, &mut budget), Err(TOO_MANY_LISTED));
    let fits = &paths[..MAX_LISTED];
    let mut lister = |dir: &[u8]| list_in(fits, dir);
    let found = expand_word(b"/w/*", &mut lister, &mut budget).expect("at the bound");
    assert_eq!(found.len(), MAX_LISTED);
}
