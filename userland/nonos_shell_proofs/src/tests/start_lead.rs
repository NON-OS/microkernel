// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The assignments in front of a command, found before expansion
//! (nonos_shell::start_lead): a value, quoted or not, is one word, a quote
//! starts no assignment, an expansion
//! never makes an assignment, and a session holds its variables to the
//! bounds the Terminal `set` and `export` share.

use nonos_shell::alias_expand::alias_expand;
use nonos_shell::expand::expand;
use nonos_shell::parse::parse;
use nonos_shell::session::{Session, MAX_VALUE};
use nonos_shell::start_lead::{split, value};

pub(super) type Vars = Vec<(Vec<u8>, Vec<u8>)>;

pub(super) fn words(line: &[u8]) -> Vec<Vec<u8>> {
    let argv = parse(line);
    argv.argv[..argv.argc].iter().map(|w| w.to_vec()).collect()
}

/// The names and values the leading assignments of `line` give, and the
/// words of the command after them.
pub(super) fn read(line: &[u8], vars: &Vars) -> (Vec<(String, String)>, Vec<Vec<u8>>) {
    let (lead, rest) = split(line).expect("no refusal");
    let text = |b: &[u8]| String::from_utf8_lossy(b).into_owned();
    let lead = lead.iter().map(|(n, v)| (text(n), text(&value(v, vars, 0)))).collect();
    (lead, words(&expand(rest, vars, 0)))
}

pub(super) fn pairs(list: &[(&str, &str)]) -> Vec<(String, String)> {
    list.iter().map(|(n, v)| (n.to_string(), v.to_string())).collect()
}

#[test]
fn a_value_expands_as_one_word_and_is_never_split() {
    let vars = vec![(b"V".to_vec(), b"a b".to_vec())];
    let (lead, cmd) = read(b"X=$V tokei -v", &vars);
    assert_eq!(lead, pairs(&[("X", "a b")]), "one value, spaces and all");
    assert_eq!(cmd, [b"tokei".to_vec(), b"-v".to_vec()]);
}

/// A line and the leading assignments it should hold.
type Case = (&'static [u8], &'static [(&'static str, &'static str)]);

#[test]
fn a_quoted_value_is_one_word_and_its_quotes_are_posix() {
    let vars = vec![(b"X".to_vec(), b"x".to_vec()), (b"V".to_vec(), b"a b".to_vec())];
    let cases: [Case; 6] = [
        (b"A=\"x y\" cmd", &[("A", "x y")]),
        (b"A='$X' cmd", &[("A", "$X")]),
        (b"A=1\"x\" cmd", &[("A", "1x")]),
        (b"A=1\"x y\" cmd", &[("A", "1x y")]),
        (b"A=\"a b\" B=c cmd", &[("A", "a b"), ("B", "c")]),
        (b"A=\"it's $V\"'$X' cmd", &[("A", "it's a b$X")]),
    ];
    for (line, want) in cases {
        let (lead, cmd) = read(line, &vars);
        assert_eq!(lead, pairs(want), "{}", String::from_utf8_lossy(line));
        assert_eq!(cmd, [b"cmd".to_vec()], "{}", String::from_utf8_lossy(line));
    }
}

#[test]
fn a_word_that_starts_with_a_quote_is_no_assignment() {
    let vars = vec![(b"X".to_vec(), b"x".to_vec())];
    assert_eq!(read(b"\"A=1\" cmd", &vars), (vec![], vec![b"A=1".to_vec(), b"cmd".to_vec()]));
    assert_eq!(read(b"'A=$X' cmd", &vars), (vec![], vec![b"A=$X".to_vec(), b"cmd".to_vec()]));
    let (lead, cmd) = read(b"A=1 \"B=2\" cmd", &vars);
    assert_eq!((lead, cmd.len()), (pairs(&[("A", "1")]), 2), "the lead ends at the quote");
}

#[test]
fn an_expansion_never_makes_an_assignment() {
    let vars = vec![(b"V".to_vec(), b"A=1 tokei".to_vec())];
    let (lead, cmd) = read(b"$V", &vars);
    assert!(lead.is_empty(), "the line as typed holds no assignment");
    assert_eq!(cmd, [b"A=1".to_vec(), b"tokei".to_vec()]);
    let (lead, rest) = split(b"A=1 B=2").expect("no refusal");
    assert_eq!(lead.len(), 2);
    assert!(rest.iter().all(u8::is_ascii_whitespace), "alone on the line");
}

/// The alias of the first word after them is looked up with the blanks
/// `split` and `parse` read, a tab among them.
#[test]
fn an_alias_is_looked_up_after_them_past_any_blank() {
    let aliases = vec![(b"ll".to_vec(), b"ls -l".to_vec())];
    for line in [&b"A=1 ll -a"[..], b"A=1\tll\t-a"] {
        let (lead, rest) = split(line).expect("no refusal");
        assert_eq!(lead.len(), 1);
        let want = [b"ls".to_vec(), b"-l".to_vec(), b"-a".to_vec()];
        assert_eq!(words(&alias_expand(rest, &aliases)), want);
    }
}

#[test]
fn a_session_and_the_terminal_set_through_one_rule() {
    let mut s = Session::default();
    assert!(s.set_var(b"A", &vec![b'v'; MAX_VALUE]));
    assert!(!s.set_var(b"A", &vec![b'v'; MAX_VALUE + 1]), "the bound of assign");
    assert_eq!(s.var(b"A").map(<[u8]>::len), Some(MAX_VALUE), "kept its value");
}
