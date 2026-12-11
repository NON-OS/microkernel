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

//! A shell script the coder wrote in bash where the box runs a strict POSIX
//! sh. The error such a script dies with names a line and no remedy
//! ("Bad for loop variable"), and a small model given it alone wrote the
//! same script again (benchmark project 08-reverse-lines). Each form that is not
//! POSIX is named to the next attempt with the form that is. The scripts
//! are read as text, never run.

use super::posix_rules::RULES;
use crate::tree::Change;

/// Each form in the written `.sh` files that a POSIX sh does not take, with
/// its line and the POSIX way, for the next attempt; nothing when all is POSIX.
pub fn bashisms(changes: &[Change]) -> String {
    let mut out = String::new();
    for c in changes.iter().filter(|c| c.path.ends_with(".sh")) {
        let Some(text) = c.after.as_deref().map(String::from_utf8_lossy) else { continue };
        let bare = bare(&text);
        let found: Vec<String> = RULES
            .iter()
            .filter_map(|r| {
                let line = bare.lines().position(|l| (r.found)(l))?;
                Some(format!("- line {}: {}\n", line + 1, r.instead))
            })
            .collect();
        if !found.is_empty() {
            out.push_str(&format!(
                "\n{} is run by a strict POSIX sh, which does not take all of it:\n{}",
                c.path,
                found.concat()
            ));
        }
    }
    out
}

/// The script with what is not code made blank, line for line: comments,
/// the text between single quotes (an awk program, say) and any character
/// a backslash escapes. Text between double quotes stays, since the shell
/// expands it. The quote that opens `$'...'` is kept, so the form shows.
pub fn bare(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let (mut single, mut double, mut prev) = (false, false, '\n');
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        let keep = match c {
            '\n' => true,
            '\'' if !double => {
                single = !single;
                single && prev == '$'
            }
            _ if single => false,
            '\\' => {
                out.push(' ');
                chars.next().is_some_and(|n| n == '\n')
            }
            '"' => {
                double = !double;
                false
            }
            '#' if !double && prev.is_whitespace() => {
                while chars.next_if(|n| *n != '\n').is_some() {
                    out.push(' ');
                }
                false
            }
            _ => true,
        };
        out.push(match (keep, c) {
            (true, '\\') => '\n',
            (true, _) => c,
            (false, _) => ' ',
        });
        prev = c;
    }
    out
}
