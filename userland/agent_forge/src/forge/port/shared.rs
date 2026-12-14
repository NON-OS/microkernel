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
//! A request handler class that keeps its data in names its class body
//! binds, as `todos = {}` and `next_id = 1` changed as TodoHandler.todos
//! and TodoHandler.next_id. The class lives as long as the process, so
//! every server made in it shares one copy, and a test that starts a
//! server of its own finds what an earlier test stored: benchmark project
//! 42-todo-api, attempts three to five of a later run, got the title
//! 'milk' of an earlier test back for the todo with id 1, and was told
//! instead to read the parts of its path again. Named only when the
//! failed assertion holds a value the failed test never wrote. The files
//! of the coder are read as text, never run.

use super::super::closed::indent;
use super::super::handler::handler;
use crate::tree::Change;

/// Each handler class in the written Python files that keeps data in its
/// class body, as a sentence for the next attempt, when the failed
/// assertion holds a value from elsewhere; nothing otherwise.
pub fn shared(changes: &[Change], report: &str) -> String {
    let Some(value) = foreign(report) else { return String::new() };
    let mut out = String::new();
    for c in changes.iter().filter(|c| c.path.ends_with(".py")) {
        let Some(text) = c.after.as_deref().map(String::from_utf8_lossy) else { continue };
        for (class, line, names) in stores(&text) {
            let first = &names[0];
            out.push_str(&format!(
                "\nIn {}, line {line}: {class} keeps {} in its class body, and the class lives \
                 as long as the process, so every server made in it shares one copy: a test \
                 that starts its own server finds what an earlier test stored ('{value}', \
                 which the failed test never sent). Keep that data on each server: set \
                 server.{first} = ... where the server is made, and read and change \
                 self.server.{first} in {class}.\n",
                c.path,
                names.join(" and ")
            ));
        }
    }
    out
}

/// (class, line of its first, names) of each handler class whose body
/// binds names to an empty container or a whole number, a type annotation
/// read past and the names Python gives a meaning (`__slots__`) left out.
fn stores(text: &str) -> Vec<(String, usize, Vec<String>)> {
    let mut found: Vec<(String, usize, Vec<String>)> = Vec::new();
    let mut class: Option<(String, usize, Option<usize>)> = None;
    for (k, line) in text.lines().enumerate() {
        let (code, d) = (line.trim(), indent(line));
        if code.is_empty() || code.starts_with('#') {
            continue;
        }
        class = class.filter(|(_, at, _)| d > *at);
        if let Some(name) = handler(line) {
            class = Some((name, d, None));
            continue;
        }
        let Some((name, _, body)) = class.as_mut() else { continue };
        if *body.get_or_insert(d) != d {
            continue;
        }
        let Some((bound, value)) = code.split_once(" = ") else { continue };
        let bound = bound.split(':').next().unwrap_or(bound).trim();
        let kept = ["{}", "[]", "dict()", "list()", "set()"].contains(&value.trim())
            || value.trim().bytes().all(|b| b.is_ascii_digit());
        if !kept || bound.starts_with("__") {
            continue;
        }
        match found.last_mut() {
            Some((c, _, names)) if c == name => names.push(bound.to_string()),
            _ => found.push((name.clone(), k + 1, vec![bound.to_string()])),
        }
    }
    found
}

/// The first quoted value of the first error line of the report that the
/// lines above it, the failed test among them, do not hold.
fn foreign(report: &str) -> Option<&str> {
    let lines: Vec<&str> = report.lines().collect();
    let at = lines.iter().position(|l| l.trim_start().starts_with("E "))?;
    let test = lines[..at].join("\n");
    lines[at].split('\'').skip(1).step_by(2).find(|v| !test.contains(v))
}
