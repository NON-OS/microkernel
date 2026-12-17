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

//! A try whose except clauses name the same error twice. The first that
//! matches runs and the second never does, so what it sends is never sent:
//! benchmark project 43-url-shortener, attempt five of a run, caught
//! ValueError for a 400 and again for a 409, and the test that wanted 409
//! got 400 from a coder told only the two numbers. The files of the coder
//! are read as text, never run.

use super::super::closed::indent;
use crate::tree::Change;

/// Each except of the written Python files that names an error an except
/// above it in the same try already catches, as a sentence for the next
/// attempt; nothing when there is none.
pub fn recaught(changes: &[Change]) -> String {
    let mut out = String::new();
    for c in changes.iter().filter(|c| c.path.ends_with(".py")) {
        let Some(text) = c.after.as_deref().map(String::from_utf8_lossy) else { continue };
        for (first, again, error) in repeats(&text) {
            out.push_str(&format!(
                "\nIn {}, the except at line {again} catches {error}, which the except at line \
                 {first} of the same try catches first, so it never runs and what it sends is \
                 never sent. Raise an error of its own for that case, as `class \
                 Conflict(Exception): pass`, and catch that in place of {error} there.\n",
                c.path
            ));
        }
    }
    out
}

/// (line of the first, line of the second, error) for each error that two
/// except clauses of one try name, lines counted from 1.
fn repeats(text: &str) -> Vec<(usize, usize, String)> {
    let lines: Vec<&str> = text.lines().collect();
    let mut found = Vec::new();
    for (i, line) in lines.iter().enumerate().filter(|(_, l)| l.trim() == "try:") {
        let depth = indent(line);
        let mut seen: Vec<(usize, &str)> = Vec::new();
        for (k, l) in lines.iter().enumerate().skip(i + 1) {
            let code = l.trim();
            if code.is_empty() || code.starts_with('#') || indent(l) > depth {
                continue;
            }
            let Some(errors) = (indent(l) == depth).then(|| errors(code)).flatten() else {
                break;
            };
            for error in errors {
                match seen.iter().find(|(_, e)| *e == error) {
                    Some((first, _)) => found.push((first + 1, k + 1, error.to_string())),
                    None => seen.push((k, error)),
                }
            }
        }
    }
    found
}

/// The errors an except line names, none for a bare except; None for a
/// line that is no except.
fn errors(code: &str) -> Option<Vec<&str>> {
    let rest = code.strip_prefix("except")?;
    let named = rest.split_once(':').map_or(rest, |p| p.0);
    let named = named.split_once(" as ").map_or(named, |p| p.0);
    let named = named.trim().trim_start_matches('(').trim_end_matches(')');
    Some(named.split(',').map(str::trim).filter(|e| !e.is_empty()).collect())
}
