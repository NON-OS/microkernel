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
//! Work done in the `__init__` of a request handler after the `__init__`
//! of its base. The base handles the whole request before it returns, so
//! a line after it runs once the answer was sent, on every request
//! (benchmark project 49-health-retry: `self.server.failures -= 1` after
//! `super().__init__(...)` took one off for each request, the POST that
//! set the count included, so the health check after it answered 200
//! where the test wanted 503, and two attempts were told only the assert).
//! A value bound there, as `self.server.kv_store = KVStore()`, is made
//! again for every request, so what one request stores the next does not
//! see: it is to be made once where the server is made, not in do_GET
//! (41-kv-store, attempts five and six of a later run, told to move it to
//! do_GET and do_POST). The late line is named to be deleted, and a line
//! that already makes the value once is named too (41-kv-store, attempt six
//! of a later run, made it with the server and kept the line that made it
//! again, told only to make it once).
//! The files of the coder are read as text, never run.

use super::super::closed::indent;
use super::handler;
use crate::tree::Change;

/// The first line after the `__init__` of the base in the `__init__` of
/// each handler class of the written Python files, as a note.
pub fn late(changes: &[Change]) -> String {
    let mut out = String::new();
    for c in changes.iter().filter(|c| c.path.ends_with(".py")) {
        let Some(text) = c.after.as_deref().map(String::from_utf8_lossy) else { continue };
        let lines: Vec<&str> = text.lines().collect();
        for (i, line) in lines.iter().enumerate() {
            let Some(class) = handler(line) else { continue };
            let Some((n, code)) = after_base(&lines, i) else { continue };
            out.push_str(&format!(
                "\nIn {}, line {n}: `{code}` comes after the __init__ of the base of {class}, \
                 which handles the whole request before it returns, so this line runs after \
                 the answer was sent, once for every request. {}\n",
                c.path,
                advice(code, n, &lines)
            ));
        }
    }
    out
}

/// What to do with `code` at line `n` of `lines`: a value it binds is made
/// once with the server, other work is done where the request is answered.
fn advice(code: &str, n: usize, lines: &[&str]) -> String {
    let bound = code.split_once(" = ").and_then(|(left, value)| {
        let name = left.strip_prefix("self.server.").or(left.strip_prefix("self."))?;
        name.chars().all(|ch| ch.is_alphanumeric() || ch == '_').then_some((name, value))
    });
    match bound {
        Some((name, value)) => {
            let made = format!(
                "So {name} is made again for every request, and what one request stores the \
                 next does not see."
            );
            match once(lines, name) {
                Some((m, line)) => format!(
                    "{made} Line {m} makes it once already, as `{line}`: delete line {n}, the \
                     line that makes it again."
                ),
                None => format!(
                    "{made} Delete line {n}, make it once where the server is made, as \
                     server.{name} = {value}, and read self.server.{name} in do_GET and do_POST."
                ),
            }
        }
        None => "Do that work in do_GET or do_POST, where the request is answered.".into(),
    }
}

/// The number and code of a line that binds `name` on an object not
/// `self`, as `httpd.kv_store = KVStore()` where the server is made: the
/// late line, on `self`, is never one.
fn once<'a>(lines: &[&'a str], name: &str) -> Option<(usize, &'a str)> {
    let field = format!(".{name} = ");
    (lines.iter().enumerate().map(|(k, l)| (k + 1, l.trim())))
        .find(|(_, l)| l.contains(&field) && !l.starts_with("self.") && !l.starts_with('#'))
}

/// The line number and code of the first statement after the call of the
/// base `__init__` in the `__init__` of the class defined at line `i`.
fn after_base<'a>(lines: &[&'a str], i: usize) -> Option<(usize, &'a str)> {
    let depth = indent(lines[i]);
    let (mut init, mut based) = (None, false);
    for (k, l) in lines.iter().enumerate().skip(i + 1) {
        let code = l.trim();
        if code.is_empty() || code.starts_with('#') {
            continue;
        }
        let d = indent(l);
        if d <= depth {
            return None;
        }
        if init.is_some_and(|f| d <= f) {
            return None;
        }
        if code.starts_with("def __init__(") {
            init = Some(d);
        } else if based {
            return Some((k + 1, code));
        } else if init.is_some() && code.contains("__init__(") {
            based = true;
        }
    }
    None
}
