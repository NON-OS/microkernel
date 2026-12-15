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

//! The line of the code that sends the answer a test waited for, when it
//! sits inside an `if` with no else. When the condition is False the
//! request gets no answer at all, and the test times out with nothing in
//! the report that points at the code. In 50-pubsub, attempts four to six
//! of a run, `OK {n}` was sent only inside `if topic in subscribers:`, so
//! a PUB to a topic with no subscriber was never answered. The files of the
//! coder are read as text, never run.

use crate::tree::Change;

/// Each line of a written Python file that sends the answer `want` (the
/// literal the test compares with) inside an `if` with no else, as a
/// sentence; nothing when there is none.
pub fn guarded(changes: &[Change], want: &str) -> String {
    let Some(key) = key(want) else { return String::new() };
    let mut out = String::new();
    for c in changes.iter().filter(|c| c.path.ends_with(".py")) {
        let Some(text) = c.after.as_deref().map(String::from_utf8_lossy) else { continue };
        let lines: Vec<&str> = text.lines().collect();
        for (at, line) in lines.iter().enumerate().filter(|(_, l)| sends(l, &key)) {
            let Some(head) = guard(&lines, at) else { continue };
            out.push_str(&format!(
                "In {}, line {}, `{}` sends that answer only inside `{}` at line {}, which \
                 has no else: when the condition is False, as it was for this request, the \
                 server sends nothing. Answer on that path too.\n",
                c.path,
                at + 1,
                line.trim(),
                lines[head].trim(),
                head + 1
            ));
        }
    }
    out
}

/// The start of the answer as the code would write it: its first word and
/// the character after, as `OK ` of `"OK 0\n"`.
fn key(want: &str) -> Option<String> {
    let t = want.trim().trim_start_matches(['b', 'f', 'r']);
    let inner = t.strip_prefix(['"', '\''])?;
    let word = inner.chars().take_while(|c| c.is_alphanumeric() || *c == '_').count();
    (word > 0).then(|| inner.chars().take(word + 1).collect())
}

/// Whether a line sends a literal that starts with `key`.
fn sends(line: &str, key: &str) -> bool {
    let Some((_, rest)) =
        [".sendall(", ".send(", ".write("].iter().find_map(|c| line.split_once(c))
    else {
        return false;
    };
    rest.contains(&format!("\"{key}")) || rest.contains(&format!("'{key}"))
}

/// The line of the `if` that holds line `at` nearest it, when that `if` has
/// no else or elif; a function, a class or an elif or else reached first
/// ends the search.
fn guard(lines: &[&str], at: usize) -> Option<usize> {
    let mut deep = indent(lines[at]);
    for i in (0..at).rev() {
        let t = lines[i].trim_start();
        if t.is_empty() || t.starts_with('#') || indent(lines[i]) >= deep {
            continue;
        }
        deep = indent(lines[i]);
        if ["def ", "async def ", "class ", "elif ", "else"].iter().any(|h| t.starts_with(h)) {
            return None;
        }
        if t.starts_with("if ") {
            return (!otherwise(lines, i)).then_some(i);
        }
    }
    None
}

/// Whether the `if` at line `at` has an else or elif.
fn otherwise(lines: &[&str], at: usize) -> bool {
    let deep = indent(lines[at]);
    let next = lines[at + 1..].iter().find(|l| {
        let t = l.trim_start();
        !t.is_empty() && !t.starts_with('#') && indent(l) <= deep
    });
    next.is_some_and(|l| {
        let t = l.trim_start();
        indent(l) == deep && (t.starts_with("else") || t.starts_with("elif "))
    })
}

fn indent(line: &str) -> usize {
    line.len() - line.trim_start().len()
}
