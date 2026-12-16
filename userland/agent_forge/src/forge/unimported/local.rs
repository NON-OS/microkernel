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

//! A name a function reads and never sets, where it set the thing under
//! another name. Python says "name 'server' is not defined" and the line,
//! and a small model given that alone kept the line (benchmark project
//! 49-health-retry, attempt three of a run: start_server made the server
//! as httpd and then set server.failures). The names the function does
//! set are listed beside it. The files of the coder are read as text,
//! never run.

use super::super::closed::indent;
use super::{modules, text};
use crate::tree::Change;

/// The note for `name`, raised at line `row` of `user`, when the function
/// that holds that line sets other names and never `name`.
pub(super) fn local(user: &Change, name: &str, row: &str) -> String {
    let Some(file) = text(user) else { return String::new() };
    let lines: Vec<&str> = file.lines().collect();
    let at = row.parse::<usize>().ok().and_then(|r| r.checked_sub(1));
    let Some((k, code)) = at.and_then(|k| Some((k, *lines.get(k)?))) else {
        return String::new();
    };
    let opens = |j: &usize| {
        let l = lines[*j];
        l.trim_start().starts_with("def ") && indent(l) < indent(code)
    };
    let Some(open) = (0..k).rev().find(opens) else { return String::new() };
    let head = lines[open].trim_start();
    let (func, params) = head[4..].split_once('(').unwrap_or((&head[4..], ""));
    let params = params.split(')').next().unwrap_or("").split(',');
    let mut set: Vec<&str> = params.filter_map(|p| p.split([':', '=']).next()).collect();
    let body = lines[open + 1..]
        .iter()
        .take_while(|l| l.trim().is_empty() || indent(l) > indent(lines[open]));
    set.extend(body.filter_map(|l| assigned(l.trim())).flat_map(|n| n.split(',')));
    let mut names: Vec<&str> = Vec::new();
    for n in set.into_iter().map(|n| n.trim().trim_start_matches('*')) {
        if !n.is_empty() && n != "self" && !names.contains(&n) {
            names.push(n);
        }
    }
    if modules::known(name) || names.is_empty() || names.contains(&name) {
        return String::new();
    }
    format!(
        "\nIn {}, line {row}, `{}` reads {name}, which {func} never sets: the names it sets \
         are {}. Read the one that holds what {name} was meant to be, or set {name} before \
         this line.\n",
        user.path,
        code.trim(),
        names.join(", ")
    )
}

/// The names a plain assignment binds, as `a, b` of `a, b = f()`.
fn assigned(line: &str) -> Option<&str> {
    let (names, _) = line.split_once(" = ")?;
    names.chars().all(|c| c.is_alphanumeric() || "_, ".contains(c)).then_some(names)
}
