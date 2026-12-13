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
//! A Python request handler class, such as one based on
//! `BaseHTTPRequestHandler`, that sets data on `self` in its `__init__`.
//! The server makes a new handler for each request, so a store kept there
//! starts empty every time: a PUT is answered and the GET after it finds
//! nothing, and the test sees a 404 with no error in the code. Benchmark
//! projects 41-kv-store, 43-url-shortener and 46-counter-service ended
//! this way in every attempt. The files of the coder are read as text,
//! never run.

use super::closed::indent;
use crate::tree::Change;

/// Each such class in the written Python files, as a sentence for the
/// next attempt; nothing when there is none.
pub fn fresh(changes: &[Change]) -> String {
    let mut out = String::new();
    for c in changes.iter().filter(|c| c.path.ends_with(".py")) {
        let Some(text) = c.after.as_deref().map(String::from_utf8_lossy) else { continue };
        for (class, line, kept, early) in stores(&text) {
            if let Some((at, name)) = early {
                out.push_str(&format!(
                    "\nIn {}, line {at}: the __init__ of {class} uses self.server.{name} before \
                     the __init__ of its base, which alone sets self.server and answers the \
                     request: self.server is not there yet, so every request fails. Set \
                     server.{name} = ... where the server is made; read it in do_GET and the like.\n",
                    c.path
                ));
            }
            if kept.is_empty() {
                continue;
            }
            out.push_str(&format!(
                "\nIn {}, line {line}: the server makes a new {class} for each request, so \
                 what its __init__ sets ({}) starts again on every request, and what one \
                 request stores the next does not see. Keep that data on the one server: \
                 where the server is made, set it there once, as server.{first} = ..., and \
                 in the methods of {class} read and change self.server.{first}, since \
                 self.server is that same server for every request.\n",
                c.path,
                kept.join(", "),
                first = kept[0].trim_start_matches("self.")
            ));
        }
    }
    out
}

type Stores = (String, usize, Vec<String>, Option<(usize, String)>);
/// (class, line, attributes, early) for each handler class whose
/// `__init__` sets data on `self`, the line that of the first; early, the
/// line and name of the first `self.server.name` it sets or reads before
/// the `__init__` of its base. A read of the server is never kept data.
fn stores(text: &str) -> Vec<Stores> {
    let lines: Vec<&str> = text.lines().collect();
    let mut found = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        let Some(class) = handler(line) else { continue };
        let (depth, mut init, mut at, mut kept) = (indent(line), None, 0, Vec::new());
        let (mut based, mut early) = (false, None);
        for (k, l) in lines.iter().enumerate().skip(i + 1) {
            let code = l.trim();
            if code.is_empty() || code.starts_with('#') {
                continue;
            }
            let d = indent(l);
            if d <= depth {
                break;
            }
            if init.is_some_and(|f| d <= f) {
                init = None;
            }
            if code.starts_with("def __init__(") {
                init = Some(d);
            } else if init.is_some() && code.contains("__init__(") {
                based = true;
            } else if let Some((_, r)) = init.and(code.split_once("self.server.")) {
                let name = r.split(|c: char| !c.is_alphanumeric() && c != '_').next();
                early = early.or(name.map(|n| (k + 1, n.to_string())).filter(|_| !based));
            } else if let Some(name) = init.and_then(|_| made(code)) {
                at = if kept.is_empty() { k + 1 } else { at };
                kept.push(format!("self.{name}"));
            }
        }
        if !kept.is_empty() || early.is_some() {
            found.push((class, at, kept, early));
        }
    }
    found
}

/// The name of a class a line defines on a base that names RequestHandler.
pub(super) fn handler(line: &str) -> Option<String> {
    let (name, bases) = line.trim().strip_prefix("class ")?.split_once('(')?;
    let handles =
        bases.split(',').any(|b| b.trim().trim_end_matches("):").ends_with("RequestHandler"));
    handles.then(|| name.trim().to_string())
}

/// The attribute a line sets on `self`, but self.server (`port/owned.rs`).
fn made(code: &str) -> Option<&str> {
    assigned(code.strip_prefix("self.")?).filter(|name| *name != "server")
}

/// The name a line of code starts with when it sets that name with `=`,
/// `+=` or `-=`, a type annotation before the `=` read past.
pub(super) fn assigned(code: &str) -> Option<&str> {
    let (name, op) = code.split_at(code.find(|c: char| !c.is_alphanumeric() && c != '_')?);
    let op = op.strip_prefix(':').and_then(|t| t.find(" = ").map(|at| &t[at..])).unwrap_or(op);
    [" = ", " += ", " -= "].iter().any(|o| op.starts_with(o)).then_some(name)
}
