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
//! A Python request handler class that keeps a value as a class attribute
//! and changes it through `self`, as `next_id = 1` in the class and
//! `self.next_id += 1` in a method. The assignment binds the name on the
//! handler of one request, which the server drops after it, so the class
//! value never moves and the next request starts from it again: benchmark
//! project 42-todo-api gave every todo the id 1 in attempts four and five.
//! The value is to live on the server, not on the class: a class value is
//! shared by every server of the process, and 42-todo-api, told to change
//! the class value, got the title of an earlier test back in a later run
//! (`port/shared.rs`). A container changed in place, as
//! `self.todos[k] = v`, says nothing here. The files of the coder are read
//! as text, never run.

mod caught;
mod quoted;
mod recaught;
mod unbound;

use super::closed::indent;
use super::handler::{assigned, handler};
use crate::tree::Change;

pub use caught::caught;
pub use quoted::quoted;
pub use recaught::recaught;
pub use unbound::unbound;

/// Each such assignment in the written Python files, the first of each
/// class, as a sentence for the next attempt; nothing when there is none.
pub fn rebound(changes: &[Change]) -> String {
    let mut out = String::new();
    for c in changes.iter().filter(|c| c.path.ends_with(".py")) {
        let Some(text) = c.after.as_deref().map(String::from_utf8_lossy) else { continue };
        for (class, line, name) in rebinds(&text) {
            out.push_str(&format!(
                "\nIn {}, line {line}: self.{name} sets {name} on the {class} of one \
                 request, which the server makes for that request alone, and {class}.{name} \
                 keeps its first value, so the next request starts from it again. Keep \
                 {name} on the server instead: set server.{name} = ... where the server is \
                 made, and change self.server.{name} in place of self.{name}.\n",
                c.path
            ));
        }
    }
    out
}

/// (class, line, name) for the first method line of each handler class
/// that sets on `self` a name the class body binds.
fn rebinds(text: &str) -> Vec<(String, usize, String)> {
    let lines: Vec<&str> = text.lines().collect();
    let mut found = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        let Some(class) = handler(line) else { continue };
        let (depth, mut body, mut names) = (indent(line), None, Vec::new());
        for (k, l) in lines.iter().enumerate().skip(i + 1) {
            let code = l.trim();
            if code.is_empty() || code.starts_with('#') {
                continue;
            }
            let d = indent(l);
            if d <= depth {
                break;
            }
            if d == *body.get_or_insert(d) {
                names.extend(assigned(code));
            } else if let Some(name) = code.strip_prefix("self.").and_then(assigned) {
                if names.contains(&name) {
                    found.push((class, k + 1, name.to_string()));
                    break;
                }
            }
        }
    }
    found
}
