// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The leads `nonos_shell::start_lead` refuses, a quote left open and an
//! assignment right before a redirect or a pipe, the edges it takes as one
//! assignment, and the tab rule session scripts share with the Terminal.

use nonos_shell::session::Session;
use nonos_shell::start_lead::{split, BEFORE_OPERATOR, OPEN_QUOTE};
use nonos_shell::statements::split_program;

use super::start_lead::{pairs, read, words, Vars};
use crate::kit::{Lines, Script};

/// An assignment that leaves a quote open is refused, where `parse` still
/// reads an open quote to the end of the line.
#[test]
fn an_assignment_that_leaves_a_quote_open_is_refused() {
    for line in [&b"A=\"x cmd"[..], b"A='x", b"A=1 B=\"y cmd", b"A=\""] {
        assert_eq!(split(line), Err(OPEN_QUOTE), "{}", String::from_utf8_lossy(line));
    }
    assert_eq!(words(b"echo \"x cmd"), [b"echo".to_vec(), b"x cmd".to_vec()]);
    assert!(split(b"\"A=1 cmd").is_ok_and(|(lead, _)| lead.is_empty()), "no assignment");
    assert!(split(b"A=\"\" cmd").is_ok(), "an empty quote is closed");
}

/// No assignment reaches a redirect or a stage of a pipeline by accident.
#[test]
fn an_assignment_right_before_a_redirect_or_pipe_is_refused() {
    for line in [&b"A=1>out cmd"[..], b"A=1 | cmd", b"A=1|cmd", b"A=1 2>out cmd", b"A=1 <in"] {
        assert_eq!(split(line), Err(BEFORE_OPERATOR), "{}", String::from_utf8_lossy(line));
    }
    assert!(split(b">out cmd").is_ok_and(|(lead, _)| lead.is_empty()), "no assignment");
    let (lead, cmd) = read(b"A=1 cmd >out", &Vars::new());
    assert_eq!((lead, cmd.len()), (pairs(&[("A", "1")]), 3), "a redirect of the command");
}

#[test]
fn an_empty_value_and_a_quoted_separator_are_one_assignment() {
    assert_eq!(read(b"A= cmd", &Vars::new()), (pairs(&[("A", "")]), vec![b"cmd".to_vec()]));
    let line = b"A=\"x;y\" cmd";
    assert_eq!(split_program(line).len(), 1, "one statement");
    assert_eq!(read(line, &Vars::new()), (pairs(&[("A", "x;y")]), vec![b"cmd".to_vec()]));
}

/// Session scripts share `alias_expand`, so there too an alias name ends at
/// a tab: a deliberate change, made with the Terminal.
#[test]
fn a_session_alias_name_ends_at_a_tab_too() {
    let mut s = Session::default();
    let mut out = Lines::default();
    s.run_line(b"alias say echo said", &mut out, &mut Script::default());
    s.run_line(b"say\tb", &mut out, &mut Script::default());
    assert_eq!(out.text(), ["said b"]);
}
