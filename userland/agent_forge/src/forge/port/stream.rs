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
//! A socket read as if one recv were one message. TCP is a stream of
//! bytes: one recv can hold several lines a client sent together, or part
//! of one, so a server that parses what one recv gave as a single request
//! loses the rest and leaves the client waiting (benchmark project
//! 47-calc-rpc, attempt six of a later run: `recv(1024).decode().strip()`
//! parsed whole, and five pipelined requests timed out; 44-line-server,
//! attempts four and six, whose three lines in one packet came back as
//! one echo and the test then ran out of time). When the report holds a
//! timeout, the mark of a test that ran out of time or JSON with extra
//! data, a written Python file that calls recv and never splits what it
//! read into lines is named.
//! The files of the coder are read as text, never run.

use crate::check::TIMED_OUT;
use crate::tree::Change;

/// What a report holds when a reader waited for an answer a lost line
/// would have had, or parsed two lines as one.
const LOST: [&str; 3] = ["timed out", TIMED_OUT, "JSONDecodeError: Extra data"];

/// Ways a file reads a stream line by line.
const LINES: [&str; 5] = ["makefile(", "readline(", "split('\\n'", "split(b'\\n'", "split(\"\\n\""];

/// The first line that calls recv in each written Python file that reads
/// no line by line, when the report shows a line lost; nothing otherwise.
pub fn stream(changes: &[Change], report: &str) -> String {
    if !LOST.iter().any(|l| report.contains(l)) {
        return String::new();
    }
    let mut out = String::new();
    for c in changes.iter().filter(|c| c.path.ends_with(".py")) {
        let Some(after) = c.after.as_deref() else { continue };
        let text = String::from_utf8_lossy(after);
        if LINES.iter().any(|l| text.contains(l)) {
            continue;
        }
        let mut lines = text.lines().map(str::trim).zip(1..);
        let Some((code, n)) = lines.find(|(l, _)| l.contains(".recv(") && !l.starts_with('#'))
        else {
            continue;
        };
        out.push_str(&format!(
            "\nIn {}, line {n}, `{code}` takes what one recv gave as one message, but TCP \
             is a stream: one recv can hold several lines sent together, or part of one, \
             and the rest is lost. Read line by line: f = conn.makefile(\"rb\"), then for \
             line in f: answer each line, and write each answer with conn.sendall(bytes).\n",
            c.path
        ));
    }
    out
}
