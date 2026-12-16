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

//! An answer set and never sent. A branch that sets the answer the test
//! wanted, then leaves the loop or the function before the line that
//! sends it, closes the connection with nothing said, and pytest shows
//! only the empty read (benchmark project 44-line-server, attempts four
//! and five of two runs: QUIT set response = 'BYE', closed and broke out
//! before the sendall at the end of the loop, and the coder was told
//! nothing). Named when a test read nothing where it wanted a line. The
//! files of the coder are read as text, never run.

use super::super::indent;
use crate::tree::Change;

/// What a report holds when a test read nothing where it wanted text.
const EMPTY: [&str; 2] = ["assert b'' == b'", "assert '' == '"];

/// Each written line that sets the wanted answer and leaves its block
/// before a line that sends it, when a test read nothing; or nothing.
pub fn dropped(changes: &[Change], report: &str) -> String {
    let Some(want) = wanted(report) else { return String::new() };
    let mut out = String::new();
    for c in changes.iter().filter(|c| c.path.ends_with(".py") && !c.path.starts_with("tests/")) {
        let Some(text) = c.after.as_deref().map(String::from_utf8_lossy) else { continue };
        let lines: Vec<&str> = text.lines().collect();
        for (k, line) in lines.iter().enumerate() {
            let code = line.trim();
            let Some((name, value)) = code.split_once(" = ") else { continue };
            if value != format!("'{want}'") && value != format!("\"{want}\"") {
                continue;
            }
            let Some((at, exit)) = left(&lines, k) else { continue };
            out.push_str(&format!(
                "\nIn {}, line {}, `{code}` sets the answer the test wanted, and line {at}, \
                 `{exit}`, leaves before any line sends it, so the client reads nothing. Send \
                 {name} before the connection is closed and before the code leaves.\n",
                c.path,
                k + 1
            ));
        }
    }
    out
}

/// The line number and code of the first break, continue or return in
/// the block of line `k` after it, when no line before it sends and,
/// for a break, no line after the loop does.
fn left(lines: &[&str], k: usize) -> Option<(usize, String)> {
    let depth = indent(lines[k]);
    for (m, l) in lines.iter().enumerate().skip(k + 1) {
        let code = l.trim();
        if code.is_empty() {
            continue;
        }
        if indent(l) < depth || code.contains("send") || code.contains("write(") {
            return None;
        }
        if code == "break" && sent_after_loop(lines, k, m) {
            return None;
        }
        if ["break", "continue", "return"].contains(&code) || code.starts_with("return ") {
            return Some((m + 1, code.to_string()));
        }
    }
    None
}

/// Whether a line after the loop that line `k` is in, and in its
/// function, sends: a break out of it reaches that line.
fn sent_after_loop(lines: &[&str], k: usize, exit: usize) -> bool {
    let depth = indent(lines[k]);
    let looped = lines[..k].iter().rev().find(|l| {
        let code = l.trim_start();
        indent(l) < depth && (code.starts_with("for ") || code.starts_with("while "))
    });
    let Some(head) = looped.map(|l| indent(l)) else { return false };
    (lines[exit + 1..].iter())
        .filter(|l| !l.trim().is_empty())
        .skip_while(|l| indent(l) > head)
        .take_while(|l| indent(l) >= head)
        .any(|l| l.contains("send") || l.contains("write("))
}

/// The text a test wanted where it read nothing, without its newline.
fn wanted(report: &str) -> Option<&str> {
    let after = EMPTY.iter().find_map(|e| Some(&report[report.find(e)? + e.len()..]))?;
    let want = after.split('\'').next()?.trim_end_matches("\\n");
    (!want.is_empty()).then_some(want)
}
