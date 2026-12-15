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

//! A dict a test reads as an object. Python says "'dict' object has no
//! attribute 'port'" and no more, and a small model given it alone made the
//! same dict again (benchmark project 42-todo-api: start_server returned
//! `{'port': port, 'stop': server.shutdown}`, its sealed test reads s.port
//! and calls s.stop(), and two attempts in a row failed the same way).
//! Where a written Python file builds a dict with a key the test read as an
//! attribute, the line is named and an object asked for in its place. The
//! files of the coder are read as text, never run.

use crate::tree::Change;

const MARK: &str = "AttributeError: 'dict' object has no attribute '";

/// The attributes, in the order the report first names them, that it says
/// a dict lacks.
fn read(report: &str) -> Vec<&str> {
    let mut names = Vec::new();
    for line in report.lines() {
        let Some((_, rest)) = line.split_once(MARK) else { continue };
        let Some((name, _)) = rest.split_once('\'') else { continue };
        if !names.contains(&name) {
            names.push(name);
        }
    }
    names
}

/// Whether `code` holds `name` as a key of a dict literal.
fn key(code: &str, name: &str) -> bool {
    code.contains(&format!("'{name}':")) || code.contains(&format!("\"{name}\":"))
}

/// The file, line and code of the traceback frame nearest above the first
/// dict error, when that frame is in a written file: the code, not the
/// test, read the key.
fn reader<'a>(changes: &'a [Change], report: &'a str) -> Option<(&'a str, &'a str, &'a str)> {
    let lines: Vec<&str> = report.lines().collect();
    let end = lines.iter().position(|l| l.contains(MARK))?;
    let k = (0..end).rev().find(|k| lines[*k].trim_start().starts_with("File \""))?;
    let (file, rest) = lines[k].trim_start()[6..].split_once("\", line ")?;
    let path = changes.iter().map(|c| c.path.as_str()).find(|p| file.ends_with(*p))?;
    Some((path, rest.split(',').next()?, lines.get(k + 1)?.trim()))
}

/// For each line of a written Python file that builds a dict with keys the
/// report says a dict lacks as attributes, a sentence for the next attempt.
pub fn keyed(changes: &[Change], report: &str) -> String {
    let names = read(report);
    let by = reader(changes, report);
    let mut out = String::new();
    for c in changes.iter().filter(|c| c.path.ends_with(".py")) {
        let Some(text) = c.after.as_deref().map(String::from_utf8_lossy) else { continue };
        for (k, line) in text.lines().enumerate() {
            let keys: Vec<&str> = names.iter().copied().filter(|n| key(line, n)).collect();
            if keys.is_empty() {
                continue;
            }
            let dotted = keys.iter().map(|n| format!(".{n}")).collect::<Vec<_>>().join(" and ");
            let given = keys.iter().map(|n| format!("{n}=...")).collect::<Vec<_>>().join(", ");
            let who = match by {
                Some((path, n, code)) => format!("{path}, line {n}, `{code}` reads"),
                None => "The test reads".to_string(),
            };
            out.push_str(&format!(
                "\n{who} {dotted} as attributes, and {}, line {}, gives it a dict with \
                 those keys: `{}`. A dict has keys, not attributes: give an object that has \
                 them, such as types.SimpleNamespace({given}).\n",
                c.path,
                k + 1,
                line.trim()
            ));
        }
    }
    out
}
