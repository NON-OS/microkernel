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
                 the answer was sent, once for every request. Do that work in do_GET or \
                 do_POST, where the request is answered.\n",
                c.path
            ));
        }
    }
    out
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
