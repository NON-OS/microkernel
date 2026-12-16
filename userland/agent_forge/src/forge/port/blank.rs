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
//! A line stripped as it is read and then tested for the end of the
//! stream: `data = conn.recv(1024).decode().strip()` and then `if not
//! data: break`. An empty line a client sends ("\n") strips to '' and is
//! taken for a closed connection, so the server stops answering and the
//! client reads '' (benchmark project 44-line-server, attempts two to six
//! of a later run, whose test sent "" and was told nothing of it). A line
//! a loop over the stream gave, decoded, is a read too: `for line in f:`
//! and `data = line.decode('utf-8').strip()` (the same project, attempts
//! three to six of a later run, told nothing). Stripping it again in the
//! test, `if not data.strip():`, changes nothing (the same project, attempt
//! three of a third run, told nothing). Named when the report shows
//! an empty answer where a line was expected. The files of the coder are
//! read as text, never run.

use crate::tree::Change;

/// What a report holds when a test got an empty answer.
const EMPTY: [&str; 2] = ["assert '' == ", "assert b'' == "];

/// Each written Python line that strips what it reads, with the test for
/// emptiness after it, when the report shows an empty answer.
pub fn blank(changes: &[Change], report: &str) -> String {
    if !EMPTY.iter().any(|e| report.contains(e)) {
        return String::new();
    }
    let mut out = String::new();
    for c in changes.iter().filter(|c| c.path.ends_with(".py")) {
        let Some(text) = c.after.as_deref().map(String::from_utf8_lossy) else { continue };
        let lines: Vec<&str> = text.lines().map(str::trim).collect();
        for (k, code) in lines.iter().enumerate() {
            let Some(name) = stripped(code) else { continue };
            let test = format!("if not {name}");
            let empty = |l: &&str| {
                l.strip_prefix(&test)
                    .is_some_and(|r| r.starts_with(':') || r.starts_with(".strip():"))
            };
            let Some(m) = lines[k + 1..].iter().position(empty) else { continue };
            out.push_str(&format!(
                "\nIn {}, line {}, `{code}` strips the line it reads before line {} tests \
                 it for the end of the stream, so an empty line the client sends (\"\\n\") \
                 strips to '' and is taken for a closed connection: the server stops \
                 answering and the client reads ''. Test what the read returned against \
                 b'' before you strip it, and answer an empty line as a command.\n",
                c.path,
                k + 1,
                k + m + 2
            ));
        }
    }
    out
}

/// The name a line sets to a read of a socket or file, or a line of one
/// decoded, stripped.
fn stripped(code: &str) -> Option<&str> {
    let (name, value) = code.split_once(" = ")?;
    let read = [".recv(", ".readline(", ".decode("].iter().any(|r| value.contains(r));
    (read && value.contains(".strip()") && !name.contains(' ')).then_some(name)
}
