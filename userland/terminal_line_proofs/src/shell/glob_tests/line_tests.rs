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

//! Whole lines: what is expanded, what is copied as typed, and what the
//! parser then reads.

use nonos_shell::glob::{glob_line, BOTH_QUOTES, MAX_NAMES, TOO_MANY_NAMES};
use nonos_shell::parse::parse;

use super::tree::{list, list_in, TREE};

fn line(text: &str) -> String {
    let out = glob_line(text.as_bytes(), &mut list).expect("within bounds");
    String::from_utf8(out).expect("utf-8")
}

fn argv(text: &str) -> Vec<String> {
    let out = glob_line(text.as_bytes(), &mut list).expect("within bounds");
    let a = parse(&out);
    a.argv[..a.argc].iter().map(|w| String::from_utf8_lossy(w).into_owned()).collect()
}

/// The line of the report: the bundle directory, not a directory named `*`.
#[test]
fn ls_of_the_toolchains_reaches_the_bundle() {
    assert_eq!(line("ls -l /toolchains/*"), "ls -l /toolchains/rust");
}

#[test]
fn each_match_is_one_word_in_order() {
    assert_eq!(argv("wc *.rs c.txt"), ["wc", "a.rs", "b.rs", "c.txt"]);
}

#[test]
fn quoted_and_escaped_patterns_stay_literal() {
    assert_eq!(line("echo '*.rs' \"*.rs\""), "echo '*.rs' \"*.rs\"");
    assert_eq!(line("echo \\*.rs"), "echo \\*.rs");
}

#[test]
fn a_pattern_with_no_match_stays_as_typed() {
    assert_eq!(line("ls *.zig  [z]"), "ls *.zig  [z]");
}

#[test]
fn the_word_a_redirect_writes_to_is_never_expanded() {
    assert_eq!(line("cat *.txt > *.rs"), "cat c.txt > *.rs");
    assert_eq!(line("cat <*.txt"), "cat <*.txt");
    assert_eq!(line("cat c.txt 2>&1 *.txt"), "cat c.txt 2>&1 c.txt");
    assert_eq!(line("ls *.txt | grep *.txt"), "ls c.txt | grep c.txt");
}

#[test]
fn a_name_that_would_end_a_word_is_quoted() {
    assert_eq!(argv("cat my*"), ["cat", "my file"]);
    assert_eq!(argv("cat q*"), ["cat", "q'b"]);
    assert_eq!(line("cat x\\[*"), "cat x[1]");
}

#[test]
fn a_name_with_both_quote_marks_refuses_the_line() {
    let mut lister = |dir: &[u8]| list_in(&["/q/a'b\"c"], dir);
    assert_eq!(glob_line(b"cat /q/*", &mut lister), Err(BOTH_QUOTES));
}

#[test]
fn a_line_past_its_names_is_refused() {
    let wide: Vec<String> = (0..=MAX_NAMES).map(|i| format!("/w/f{i:03}")).collect();
    let paths: Vec<&str> = wide.iter().map(String::as_str).collect();
    let mut lister = |dir: &[u8]| list_in(&paths, dir);
    assert_eq!(glob_line(b"echo /w/*", &mut lister), Err(TOO_MANY_NAMES));
    let mut lister = |dir: &[u8]| list_in(&paths[..MAX_NAMES], dir);
    let out = glob_line(b"echo /w/*", &mut lister).expect("at the bound");
    assert_eq!(out.split(|&b| b == b' ').count(), MAX_NAMES.saturating_add(1));
    assert!(parse(&out).cut, "the parser then refuses the word past its own bound");
    assert!(TREE.len() < MAX_NAMES);
}

#[test]
fn a_line_without_patterns_is_unchanged() {
    for text in ["", "   ", "echo hi", "a&&b", "x=1 y", "echo 'unterminated *"] {
        assert_eq!(line(text), text);
    }
}

/// The terminal expands after `$` and before the parser reads the line,
/// and a refused line runs nothing.
#[test]
fn the_terminal_expands_between_variables_and_the_parser() {
    let run = include_str!("../../../../capsule_terminal/src/event/run_line.rs");
    let at = |needle: &str| run.find(needle).expect(needle);
    let vars = at("command::expand(&aliased");
    let globbed = at("glob_line(&expanded");
    let parsed = at("command::parse(&globbed)");
    assert!(vars < globbed && globbed < parsed);
    let refused = run.get(globbed..parsed).expect("between");
    assert!(refused.contains("push_error(why)") && refused.contains("continue;"));
}
