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

//! A name a test imports from a module that holds it only indented: a
//! method of a class or a function inside a function. Python says "cannot
//! import name 'start_server' from 'pubsub.server'" and no more, and a
//! small model given it alone kept the method where it was, or blamed the
//! test (benchmark project 50-pubsub, all six attempts). Where the module
//! is a file the attempt wrote, the line and the class it sits in are
//! named. The files of the coder are read as text, never run.

mod elsewhere;

use super::closed::indent;
use crate::tree::Change;

pub use elsewhere::elsewhere;

const MARK: &str = "cannot import name '";

/// For each name the report says cannot be imported from a written file
/// that defines it only indented, a sentence for the next attempt.
pub fn nested(changes: &[Change], report: &str) -> String {
    let mut out = String::new();
    for line in report.lines() {
        let Some((name, module, path)) = missed(line) else { continue };
        let Some(c) = changes.iter().find(|c| path.ends_with(&format!("/{}", c.path))) else {
            continue;
        };
        let Some(text) = c.after.as_deref().map(String::from_utf8_lossy) else { continue };
        let Some((at, inside)) = indented(&text, name) else { continue };
        let note = format!(
            "\nIn {}, {name} is defined at line {at} inside {inside}, so `from {module} import \
             {name}` finds no {name}: write {name} at the top level of the module, with no \
             indent.\n",
            c.path
        );
        if !out.contains(&note) {
            out.push_str(&note);
        }
    }
    out
}

/// (name, module, path) of a report line `cannot import name 'N' from 'M' (P)`.
fn missed(line: &str) -> Option<(&str, &str, &str)> {
    let rest = &line[line.find(MARK)? + MARK.len()..];
    let (name, rest) = rest.split_once("' from '")?;
    let (module, rest) = rest.split_once("' (")?;
    Some((name, module, rest.split_once(')')?.0))
}

/// The line of an indented `def name(` or `class name`, and the class or
/// function it sits in, when `text` holds no definition of `name` at the
/// top level; nothing when the line around it is not a class or function.
fn indented(text: &str, name: &str) -> Option<(usize, String)> {
    let lines: Vec<&str> = text.lines().collect();
    let defines = |l: &str| defines(l, name);
    if lines.iter().any(|l| indent(l) == 0 && defines(l)) {
        return None;
    }
    let at = lines.iter().position(|l| indent(l) > 0 && defines(l))?;
    let inside =
        lines[..at].iter().rev().find(|l| indent(l) < indent(lines[at]) && !l.trim().is_empty())?;
    let head = inside.trim().trim_end_matches(':');
    let head = head.strip_prefix("async ").unwrap_or(head);
    let (kind, rest) = head.split_once(' ')?;
    let kind = match kind {
        "class" => "class",
        "def" => "function",
        _ => return None,
    };
    let owner = rest.split(['(', ':']).next()?.trim();
    Some((at + 1, format!("{kind} {owner}")))
}

/// Whether `line`, its indent aside, defines `name`: `def name(`, `class
/// name(` or `class name:`, or `name =`.
pub(super) fn defines(line: &str, name: &str) -> bool {
    let code = line.trim_start();
    let code = code.strip_prefix("async ").unwrap_or(code);
    let after = code.strip_prefix("def ").or_else(|| code.strip_prefix("class "));
    after.is_some_and(|a| a.starts_with(name) && a[name.len()..].starts_with(['(', ':']))
        || code.starts_with(&format!("{name} ="))
}
