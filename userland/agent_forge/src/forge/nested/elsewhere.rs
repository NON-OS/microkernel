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

//! A name a test imports from a module that neither defines nor imports
//! it, while another file the attempt wrote defines it at its top level.
//! Python says "cannot import name 'CalcError' from 'calc'" and no more,
//! and a small model given it alone wrote the package again with the class
//! still only in its lexer (benchmark project 31-calc, attempts two to
//! six). The module, the file that defines the name and the import that
//! joins them are named. A name no written file defines is named as such,
//! with the module to define it in, unless that is the __init__.py of a
//! package, where the name may be a module left out: told only that it
//! cannot be imported, a small model wrote the server again with no
//! start_server (benchmark project 48-notes-api, attempt three). The files
//! of the coder are read as text, never run.

use super::super::closed::indent;
use super::{defines, missed};
use crate::tree::Change;

/// For each name the report says cannot be imported from a written file
/// that neither defines nor imports it, where another written file
/// defines it at its top level or none defines it, a sentence for the next
/// attempt.
pub fn elsewhere(changes: &[Change], report: &str) -> String {
    let mut out = String::new();
    for line in report.lines() {
        let Some((name, module, path)) = missed(line) else { continue };
        let Some(c) = changes.iter().find(|c| path.ends_with(&format!("/{}", c.path))) else {
            continue;
        };
        let Some(text) = c.after.as_deref().map(String::from_utf8_lossy) else { continue };
        if text.lines().any(|l| defines(l, name)) || imports(&text, name) {
            continue;
        }
        let top = |d: &&Change| d.path.ends_with(".py");
        let found = changes.iter().filter(top).find_map(|d| {
            let text = String::from_utf8_lossy(d.after.as_deref()?);
            let at = text.lines().position(|l| indent(l) == 0 && defines(l, name))?;
            Some((d.path.as_str(), at + 1))
        });
        let anywhere = changes.iter().filter(top).any(|d| {
            let text = d.after.as_deref().map(String::from_utf8_lossy).unwrap_or_default();
            text.lines().any(|l| defines(l, name))
        });
        let note = match found {
            Some((other, at)) => format!(
                "\n{} neither defines nor imports {name}, so `from {module} import {name}` finds \
                 none; {other} defines it at line {at}. Add `from {} import {name}` to {}.\n",
                c.path,
                joined(&c.path, other),
                c.path
            ),
            None if !anywhere && !c.path.ends_with("__init__.py") => format!(
                "\n{} neither defines nor imports {name}, and no file the attempt wrote defines \
                 it, so `from {module} import {name}` finds none. Define {name} at the top level \
                 of {}, as the project asks.\n",
                c.path, c.path
            ),
            None => continue,
        };
        if !out.contains(&note) {
            out.push_str(&note);
        }
    }
    out
}

/// Whether an import of `text` names `name`, one written over lines in
/// parentheses as well.
fn imports(text: &str, name: &str) -> bool {
    let mut open = false;
    let word = |w: &str| w.trim_matches(|c: char| "(), ".contains(c)) == name;
    text.lines().map(str::trim).any(|code| {
        let names = match code.split_once(" import ") {
            Some((head, names)) if head.starts_with("from ") => names,
            _ if open => code,
            _ => code.strip_prefix("import ").unwrap_or(""),
        };
        open = (open || names.starts_with('(')) && !names.contains(')');
        names.split([',', ' ']).any(word)
    })
}

/// The module `other` is imported as from `module`: relative when both
/// are in one folder, else its dotted path below `src/`.
fn joined(module: &str, other: &str) -> String {
    let (dir, stem) = other.rsplit_once('/').unwrap_or(("", other));
    let stem = stem.trim_end_matches(".py");
    if module.rsplit_once('/').map_or("", |(d, _)| d) == dir {
        return format!(".{stem}");
    }
    let below = other.strip_prefix("src/").unwrap_or(other).trim_end_matches(".py");
    below.replace('/', ".")
}
