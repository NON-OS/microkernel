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

//! A Python function that starts a thread on a resource it opened with a
//! `with` statement and returns from inside the block: `with
//! TCPServer(...) as httpd:` and `Thread(target=httpd.serve_forever)`. The
//! block closes the resource as the function returns, the thread then
//! serves a closed socket, and the test fails with "Connection reset by
//! peer" or "Connection refused", errors that name no line of the code.
//! Benchmark projects 41-kv-store and 43-url-shortener ended this way. The
//! files of the coder are read as text, never run.

use crate::tree::Change;

/// Each such return in the written Python files, as a sentence for the
/// next attempt; nothing when there is none.
pub fn closed(changes: &[Change]) -> String {
    let mut out = String::new();
    for c in changes.iter().filter(|c| c.path.ends_with(".py")) {
        let Some(text) = c.after.as_deref().map(String::from_utf8_lossy) else { continue };
        for (name, line) in escapes(&text) {
            out.push_str(&format!(
                "\nIn {}, line {line} returns from inside the with block that opened \
                 {name}, while a thread started in the block still uses {name}: the \
                 block closes {name} as the function returns. Open {name} without \
                 with, and close it in the function the caller stops it with.\n",
                c.path
            ));
        }
    }
    out
}

/// (name, line) for each `with ... as name:` block that starts a thread
/// naming `name` and holds a `return` with a value, outside any function
/// defined in the block; the line is that of the first such return.
fn escapes(text: &str) -> Vec<(String, usize)> {
    let lines: Vec<&str> = text.lines().collect();
    let mut found = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        let Some(name) = opened(line) else { continue };
        let depth = indent(line);
        let (mut thread, mut ret, mut inner) = (false, None, None::<usize>);
        for (k, l) in lines.iter().enumerate().skip(i + 1) {
            let code = l.trim();
            if code.is_empty() || code.starts_with('#') {
                continue;
            }
            let d = indent(l);
            if d <= depth {
                break;
            }
            if inner.is_some_and(|f| d > f) {
                continue;
            }
            inner = (code.starts_with("def ") || code.starts_with("async def ")).then_some(d);
            thread |= code.contains("Thread(") && names(code, &name);
            if ret.is_none() && code.starts_with("return ") {
                ret = Some(k + 1);
            }
        }
        if let (true, Some(at)) = (thread, ret) {
            found.push((name, at));
        }
    }
    found
}

/// The name a `with` line binds with its last `as`, when it binds one.
fn opened(line: &str) -> Option<String> {
    let code = line.trim().strip_prefix("with ")?.strip_suffix(':')?;
    let name = code.rsplit_once(" as ")?.1.trim();
    let word = !name.is_empty() && name.chars().all(|c| c.is_alphanumeric() || c == '_');
    word.then(|| name.to_string())
}

/// Whether `code` holds `name` as a whole word.
pub(super) fn names(code: &str, name: &str) -> bool {
    let part = |c: char| c.is_alphanumeric() || c == '_';
    code.match_indices(name).any(|(at, _)| {
        let before = code[..at].chars().next_back().is_none_or(|c| !part(c));
        let after = code[at + name.len()..].chars().next().is_none_or(|c| !part(c));
        before && after
    })
}

/// Whether a `return` line gives `name` itself, alone or as an item of a
/// tuple, and not only as an argument of a call or a part of an expression.
pub(super) fn returned(code: &str, name: &str) -> bool {
    let Some(value) = code.strip_prefix("return ").map(str::trim) else { return false };
    let value = value.strip_prefix('(').and_then(|v| v.strip_suffix(')')).unwrap_or(value);
    let mut depth = 0;
    let mut top = |c: char| {
        depth += match c {
            '(' | '[' | '{' => 1,
            ')' | ']' | '}' => -1,
            _ => 0,
        };
        c == ',' && depth == 0
    };
    value.split(&mut top).any(|item| item.trim() == name)
}

/// How many leading spaces and tabs `line` has.
pub(super) fn indent(line: &str) -> usize {
    line.len() - line.trim_start().len()
}
