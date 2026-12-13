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
//! The error of a program a test ran. A test of a command-line tool or a
//! A test shows the stderr of the program it ran, and the program wrote
//! its own error there: a line the code prints itself. A small model reads
//! that line as the cause and mends the message or the test, where the
//! cause is a condition of its own code that held. The line that prints it
//! is named, with the condition it sits under and the arguments the test
//! gave the program.

use super::stderr::{unquote, TRACEBACK};
use crate::tree::Change;

/// The fewest fixed characters a printed literal must share with the line
/// it is said to have printed.
const LEAST: usize = 8;

/// Where the code of `changes` printed a line a quoted `stderr=` of
/// `report` holds; nothing when no such line is printed by it.
pub fn printed(changes: &[Change], report: &str) -> String {
    for line in report.lines() {
        let Some(at) = line.find("stderr=") else { continue };
        let rest = &line[at + "stderr=".len()..];
        let Some(quote) = rest.chars().next().filter(|c| *c == '\'' || *c == '"') else {
            continue;
        };
        let text = unquote(&rest[1..], quote);
        if text.contains(TRACEBACK) {
            continue;
        }
        for said in text.lines() {
            let Some((path, n, code, under)) = source(changes, said) else { continue };
            let ran = line.split_once("args=[").and_then(|(_, a)| a.split_once(']'));
            let ran = ran.map(|(a, _)| format!(" The test ran it as [{a}].")).unwrap_or_default();
            return format!(
                "\nThe program printed `{said}` itself: line {n} of {path}, `{code}`{under}. \
                 That line ran, so the arguments the test gave made it run.{ran} Find why it \
                 ran for them, rather than change what it prints.\n"
            );
        }
    }
    String::new()
}

/// The file, line number, code and enclosing condition of the first line
/// of `changes` whose string literal prints `said`.
fn source(changes: &[Change], said: &str) -> Option<(String, usize, String, String)> {
    for c in changes {
        let Some(after) = c.after.as_deref() else { continue };
        let text = String::from_utf8_lossy(after);
        let lines: Vec<&str> = text.lines().collect();
        for (at, code) in lines.iter().enumerate() {
            if !literals(code).iter().any(|l| prints(l, said)) {
                continue;
            }
            let indent = |l: &str| l.len() - l.trim_start().len();
            let opens = |l: &&&str| !l.trim().is_empty() && indent(l) < indent(code);
            let under = lines[..at].iter().rev().find(opens).map(|l| l.trim());
            let under = under.filter(|l| l.ends_with(':')).map(|l| format!(", under `{l}`"));
            let code = code.trim().to_string();
            return Some((c.path.clone(), at + 1, code, under.unwrap_or_default()));
        }
    }
    None
}

/// Whether the literal `lit`, its `{...}` fields read as any text, gives
/// `said`: its fixed parts in order, LEAST characters of them at least.
fn prints(lit: &str, said: &str) -> bool {
    let mut parts = Vec::new();
    let mut rest = lit;
    while let Some((head, tail)) = rest.split_once('{') {
        parts.push(head);
        rest = tail.split_once('}').map_or("", |(_, t)| t);
    }
    parts.push(rest);
    let fixed: usize = parts.iter().map(|p| p.len()).sum();
    let mut from = 0;
    fixed >= LEAST
        && parts.iter().all(|p| match said[from..].find(p) {
            Some(at) => {
                from += at + p.len();
                true
            }
            None => false,
        })
}

/// The string literals of one line of code, quoted by ' or ", each as
/// the lines its text holds.
fn literals(code: &str) -> Vec<String> {
    let (mut out, mut at) = (Vec::new(), 0);
    while let Some(open) = code[at..].find(['\'', '"', '#']).map(|o| at + o) {
        let quote = code[open..].chars().next().unwrap_or('#');
        let Some(len) = (quote != '#').then(|| closes(&code[open + 1..], quote)).flatten() else {
            break;
        };
        out.extend(unquote(&code[open + 1..], quote).lines().map(String::from));
        at = open + 1 + len + 1;
    }
    out
}

/// The bytes before the quote that closes a literal `quote` opened.
fn closes(s: &str, quote: char) -> Option<usize> {
    let mut escaped = false;
    s.char_indices().find_map(|(at, c)| {
        let end = !escaped && c == quote;
        escaped = !escaped && c == '\\';
        end.then_some(at)
    })
}
