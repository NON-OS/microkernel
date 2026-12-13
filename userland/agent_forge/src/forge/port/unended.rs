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

//! A reply read a line at a time and sent with no newline. The reader
//! waits for the end of a line that never comes, the sender for the next
//! request, and the test runs out of time with no error (benchmark project
//! 44-line-server, attempts two and three: the client read with readline,
//! the server sent each reply bare). Only a test that hung is read: the
//! dump of its threads must hold a frame, in a written file, stopped on a
//! line that calls readline. The files of the coder are read as text,
//! never run.

use crate::tree::Change;

/// The path, line and function of a frame of a dump of hung threads, which
/// names a line as `line 13 in request`, with no comma, where a traceback
/// has one.
pub(super) fn frame(line: &str) -> Option<(&str, usize, &str)> {
    let (path, rest) = line.trim().strip_prefix("File \"")?.split_once("\", line ")?;
    let (n, function) = rest.split_once(" in ")?;
    Some((path, n.parse().ok()?, function.trim()))
}

/// The text of `line` (counted from 1) of the written file at the end of
/// `path`, with that file.
pub(super) fn written<'a>(
    changes: &'a [Change],
    path: &str,
    line: usize,
) -> Option<(&'a Change, String)> {
    let c = changes.iter().find(|c| path.ends_with(&format!("/{}", c.path)))?;
    let text = String::from_utf8_lossy(c.after.as_deref()?).into_owned();
    Some((c, text.lines().nth(line.checked_sub(1)?)?.trim().to_string()))
}

/// For a test that hung on a readline of a written file, each line of a
/// written Python file that sends with no newline, as a sentence for the
/// next attempt; nothing otherwise.
pub fn unended(changes: &[Change], report: &str) -> String {
    let reader = report.lines().filter_map(frame).find_map(|(path, n, _)| {
        written(changes, path, n).filter(|(_, code)| code.contains("readline(")).map(|r| (r, n))
    });
    let Some(((reader, code), at)) = reader else { return String::new() };
    let mut out = String::new();
    for c in changes.iter().filter(|c| c.path.ends_with(".py") && !c.path.starts_with("tests/")) {
        let Some(text) = c.after.as_deref().map(String::from_utf8_lossy) else { continue };
        for (k, line) in text.lines().enumerate() {
            let sent = line.contains("sendall(") || line.contains(".send(");
            if !sent || line.contains("\\n") {
                continue;
            }
            out.push_str(&format!(
                "\nThe test hung at {}, line {at}: `{code}` waits for a newline, and {}, line {}, \
                 sends `{}` with none, so each side waits for the other. End each line sent \
                 with a newline.\n",
                reader.path,
                c.path,
                k + 1,
                line.trim()
            ));
        }
    }
    out
}
