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
//! server runs it as a process and asserts on what it returned, and pytest
//! shows the process on one line, its stderr a quoted string with each
//! line break written `\n`: the traceback of the program, where its error
//! is, is lost in it to a small model. The stderr of the first such
//! process that holds a traceback is written out under the report as the
//! lines it was, the last of them: the frames nearest the error, and the
//! error.

mod argv;

pub use argv::options;

pub(super) const TRACEBACK: &str = "Traceback (most recent call last)";
const MOST: usize = 12;

/// The end of the first traceback a quoted `stderr=` of `report` holds,
/// as lines; nothing when none holds one.
pub fn stderr(report: &str) -> String {
    for (at, _) in report.match_indices("stderr=") {
        let rest = &report[at + "stderr=".len()..];
        let Some(quote) = rest.chars().next().filter(|c| *c == '\'' || *c == '"') else {
            continue;
        };
        let text = unquote(&rest[1..], quote);
        if !text.contains(TRACEBACK) {
            continue;
        }
        // Lines of only carets and tildes mark a span of the line above.
        let marks = |l: &str| l.trim().chars().all(|c| matches!(c, '^' | '~'));
        let lines: Vec<&str> = text.lines().filter(|l| !marks(l)).collect();
        let tail = &lines[lines.len().saturating_sub(MOST)..];
        return format!("\nThe program the test ran failed, and wrote:\n{}\n", tail.join("\n"));
    }
    String::new()
}

/// The text of a Python string literal that `quote` opened, up to the
/// quote that closes it, its escapes of line breaks, tabs, quotes and
/// backslashes read; any other escape is kept as written.
pub(super) fn unquote(s: &str, quote: char) -> String {
    let (mut out, mut chars) = (String::new(), s.chars());
    while let Some(c) = chars.next() {
        match c {
            '\\' => match chars.next() {
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                Some(e @ ('\\' | '\'' | '"')) => out.push(e),
                Some(e) => out.extend(['\\', e]),
                None => break,
            },
            c if c == quote => break,
            c => out.push(c),
        }
    }
    out
}
