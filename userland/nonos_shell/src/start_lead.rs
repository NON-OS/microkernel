// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The `NAME=VALUE` words in front of a command, found on the line as typed,
//! before any expansion, so a value is never split into words of the command
//! and an expansion never makes an assignment (`start_env.rs`).

use alloc::vec::Vec;

use crate::expand::expand;
use crate::parse::{ends_word, operator, quoted};
use crate::start_env::assignment;
use crate::util::is_space;

/// One `NAME=VALUE` word as its name and its value as typed, quotes kept.
pub type Assignment<'a> = (&'a [u8], &'a [u8]);

/// Said when the value of an assignment leaves a quote open.
pub const OPEN_QUOTE: &[u8] = b"shell: an assignment leaves a quote open";
/// Said when an assignment comes right before a redirect or a pipe.
pub const BEFORE_OPERATOR: &[u8] = b"shell: an assignment cannot lead a redirect or a pipe";

/// The leading assignments of `line` as typed, and the text after them. A
/// word that starts with a quote has no name before its `=`, so it ends them.
///
/// # Errors
/// `OPEN_QUOTE` for a value with a quote left open, `BEFORE_OPERATOR` when
/// they lead a redirect or a pipe: an assignment set or handed on by
/// accident is no assignment at all.
pub fn split(line: &[u8]) -> Result<(Vec<Assignment<'_>>, &[u8]), &'static [u8]> {
    let mut lead = Vec::new();
    let mut at = 0;
    loop {
        let blank = line.get(at..).unwrap_or(&[]).iter().take_while(|&&b| is_space(b)).count();
        let start = at.checked_add(blank).unwrap_or(line.len());
        let end = word_end(line, start);
        match line.get(start..end).and_then(assignment) {
            Some((_, typed)) if open_quote(typed) => return Err(OPEN_QUOTE),
            Some(pair) => {
                lead.push(pair);
                at = end;
            }
            None if !lead.is_empty() && operator(line, start).is_some() => {
                return Err(BEFORE_OPERATOR)
            }
            None => return Ok((lead, line.get(at..).unwrap_or(&[]))),
        }
    }
}

/// The value of an assignment as typed, one word however it is quoted:
/// single-quoted text as it stands, the rest with `$NAME` and `$?` expanded.
#[must_use]
pub fn value(typed: &[u8], vars: &[(Vec<u8>, Vec<u8>)], status: i32) -> Vec<u8> {
    let (mut out, mut at, mut plain) = (Vec::new(), 0, 0);
    while at < typed.len() {
        let Some((quote, text, next)) = quoted(typed, at) else {
            at = at.saturating_add(1);
            continue;
        };
        out.extend(expanded(typed.get(plain..at).unwrap_or(&[]), vars, status));
        match quote {
            b'\'' => out.extend_from_slice(text),
            _ => out.extend(expanded(text, vars, status)),
        }
        (at, plain) = (next, next);
    }
    out.extend(expanded(typed.get(plain..).unwrap_or(&[]), vars, status));
    out
}

// Where the word at `at` ends: at a blank or an operator outside quotes, and
// at the end of the line for a quote left open, as `parse` reads it.
fn word_end(line: &[u8], mut at: usize) -> usize {
    while let Some(&b) = line.get(at) {
        match quoted(line, at) {
            Some((_, _, next)) => at = next,
            None if is_space(b) || ends_word(b) => break,
            None => at = at.saturating_add(1),
        }
    }
    at
}

// Whether `typed` leaves a quote open: `quoted` then runs to its end.
fn open_quote(typed: &[u8]) -> bool {
    let mut at = 0;
    while at < typed.len() {
        match quoted(typed, at) {
            Some((_, text, next)) => {
                let closed = at.checked_add(text.len()).and_then(|n| n.checked_add(2));
                if closed != Some(next) {
                    return true;
                }
                at = next;
            }
            None => at = at.saturating_add(1),
        }
    }
    false
}

// `expand` reads a `'` as a quote, but here one is only a byte inside
// double quotes, so each piece around it is expanded alone.
fn expanded(text: &[u8], vars: &[(Vec<u8>, Vec<u8>)], status: i32) -> Vec<u8> {
    let pieces: Vec<Vec<u8>> =
        text.split(|&b| b == b'\'').map(|p| expand(p, vars, status)).collect();
    pieces.join(&b'\'')
}
