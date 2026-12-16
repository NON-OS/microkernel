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
//! A name a written file uses that another written file defines and the
//! first does not import. Python says "name 'NoTransaction' is not
//! defined" and where; a small model given that alone looked for the
//! name in the file that raised it and wrote the same code again
//! (benchmark project 33-txnstore, attempts five and six: the class was
//! in src/kvtx/errors.py, src/kvtx/store.py raised it). Where the file
//! that raised it is one the attempt wrote, and another written file
//! defines the name at its top level, both are named with the import
//! that joins them. The files of the coder are read as text, never run.

mod local;
mod modules;

use std::borrow::Cow;

use super::closed::indent;
use super::nested::defines;
use crate::tree::Change;

const MARK: &str = "NameError: name '";

/// For each name the report says is not defined, in a written file, that
/// another written file defines at its top level, a sentence for the
/// next attempt, and each module of the standard library a written file
/// uses and never imports.
pub fn unimported(changes: &[Change], report: &str) -> String {
    let lines: Vec<&str> = report.lines().collect();
    let mut out = String::new();
    for (k, line) in lines.iter().enumerate() {
        let Some((_, rest)) = line.split_once(MARK) else { continue };
        let Some((name, _)) = rest.split_once("' is not defined") else { continue };
        let raised = lines[k..].iter().find_map(|l| l.trim().strip_suffix(": NameError"));
        let Some((at, row)) = raised.and_then(|r| r.rsplit_once(':')) else { continue };
        let Some(user) =
            changes.iter().find(|c| at == c.path || at.ends_with(&format!("/{}", c.path)))
        else {
            continue;
        };
        if text(user).is_none_or(|t| t.lines().any(|l| binds(l, name))) {
            continue;
        }
        let top = |c: &&Change| {
            c.path != user.path
                && c.path.ends_with(".py")
                && text(c).is_some_and(|t| t.lines().any(|l| indent(l) == 0 && defines(l, name)))
        };
        let Some(home) = changes.iter().find(top) else {
            out.push_str(&local::local(user, name, row));
            continue;
        };
        let note = format!(
            "\n{name} is defined in {}, and {} uses it without importing it: add `from {} \
             import {name}` at the top of {}.\n",
            home.path,
            user.path,
            module(&home.path),
            user.path
        );
        if !out.contains(&note) {
            out.push_str(&note);
        }
    }
    out + &modules::modules(changes)
}

/// Whether an import line binds `name`: the first part of `import a.b`,
/// the name after `as`, or a name `from m import` lists. `import
/// http.server` binds http, not server (49-health-retry, attempt three).
fn binds(line: &str, name: &str) -> bool {
    let t = line.trim();
    let list = match (t.strip_prefix("import "), t.split_once(" import ")) {
        (Some(list), _) => list,
        (None, Some((head, list))) if head.starts_with("from ") => list,
        _ => return false,
    };
    list.trim_matches(['(', ')']).split(',').any(|part| {
        let part = part.trim();
        let bound = part.rsplit_once(" as ").map_or(part.split('.').next(), |(_, a)| Some(a));
        bound.is_some_and(|b| b.trim() == name)
    })
}

/// The text of what the attempt left at a changed path.
fn text(c: &Change) -> Option<Cow<'_, str>> {
    c.after.as_deref().map(String::from_utf8_lossy)
}

/// The module a file under src/ is imported as: src/kvtx/errors.py is
/// kvtx.errors, and src/kvtx/__init__.py is kvtx.
pub(super) fn module(path: &str) -> String {
    let p = path.strip_prefix("src/").unwrap_or(path).trim_end_matches(".py");
    p.strip_suffix("/__init__").unwrap_or(p).replace('/', ".")
}
