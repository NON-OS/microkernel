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

//! A Python function defined twice in the same scope: two `def do_POST` in
//! one handler class, or two top-level `def parse`. The second replaces the
//! first without a word, so every request or call the first was written for
//! reaches the second, and the tests fail far from the cause. A run of
//! 46-counter-service ended this way, with the increment route written in a
//! `do_POST` that the reset route, a second `do_POST`, replaced. A function
//! under a decorator is left alone: `@name.setter` names one again on
//! purpose. The files of the coder are read as text, never run.

use crate::tree::Change;

/// Each function written twice in a scope, as a sentence for the next
/// attempt; nothing when there is none.
pub fn twice(changes: &[Change]) -> String {
    let mut out = String::new();
    for c in changes.iter().filter(|c| c.path.ends_with(".py")) {
        let Some(text) = c.after.as_deref().map(String::from_utf8_lossy) else { continue };
        for (class, name, first, second) in doubled(&text) {
            let whose = match class {
                Some(class) => format!("class {class} defines {name}()"),
                None => format!("{name}() is defined"),
            };
            out.push_str(&format!(
                "\nIn {}, {whose} twice, at lines {first} and {second}: the second replaces \
                 the first, so the first is never called. Keep one {name}() that does the \
                 work of both.\n",
                c.path
            ));
        }
    }
    out
}

/// A scope: its class, the indent of its functions once one is seen, and
/// each function name with the line it was last defined at.
struct Scope {
    class: Option<String>,
    indent: Option<usize>,
    seen: Vec<(String, usize)>,
}

impl Scope {
    fn new(class: Option<String>, indent: Option<usize>) -> Self {
        Scope { class, indent, seen: Vec::new() }
    }
}

/// (class, name, first line, second line) for each function defined again
/// at the top level of the file or of a top-level class.
fn doubled(text: &str) -> Vec<(Option<String>, String, usize, usize)> {
    let mut found = Vec::new();
    let (mut module, mut class) = (Scope::new(None, Some(0)), None::<Scope>);
    let mut decorated = false;
    for (at, line) in text.lines().enumerate() {
        let t = line.trim_start();
        if t.is_empty() || t.starts_with('#') {
            continue;
        }
        let indent = line.len() - t.len();
        if indent == 0 {
            class = t.strip_prefix("class ").map(|rest| Scope::new(Some(ident(rest)), None));
        }
        let scope = class.as_mut().unwrap_or(&mut module);
        let name = t.strip_prefix("async ").unwrap_or(t).strip_prefix("def ").map(ident);
        if name.is_some() && scope.indent.is_none() {
            scope.indent = Some(indent);
        }
        let under = decorated;
        if t.starts_with('@') {
            decorated = true;
        } else if name.is_some() || t.starts_with("class ") {
            decorated = false;
        }
        let Some(name) = name.filter(|_| scope.indent == Some(indent) && !under) else {
            continue;
        };
        match scope.seen.iter_mut().find(|(n, _)| *n == name) {
            Some((_, first)) => {
                found.push((scope.class.clone(), name, *first, at + 1));
                *first = at + 1;
            }
            None => scope.seen.push((name, at + 1)),
        }
    }
    found
}

fn ident(s: &str) -> String {
    s.chars().take_while(|ch| ch.is_alphanumeric() || *ch == '_').collect()
}
