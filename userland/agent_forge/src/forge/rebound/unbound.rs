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

//! A name a function reads before a later line of it binds the name. Python
//! takes a name bound anywhere in a function as local to all of it, so a
//! line above the binding raises UnboundLocalError, and a coder reading
//! that error looks for a global that is missing (benchmark project
//! 49-health-retry, attempts five and six of a run: start_server set
//! `server.failures = fail_first` three lines above `server =
//! socketserver.TCPServer(...)`, and was told nothing). The line that read
//! the name is named with the line below it that binds it. The files of
//! the coder are read as text, never run.

use crate::tree::Change;

/// What Python says of such a name, in its two wordings.
const UNBOUND: [&str; 2] = ["cannot access local variable '", "local variable '"];

/// The note for each name the report says was read before its binding, at
/// a line of a written file; nothing otherwise.
pub fn unbound(changes: &[Change], report: &str) -> String {
    let Some(name) = report.lines().find_map(|l| {
        let rest = UNBOUND.iter().find_map(|u| Some(&l[l.find(u)? + u.len()..]))?;
        rest.split_once('\'').map(|(n, _)| n)
    }) else {
        return String::new();
    };
    let mut out = String::new();
    for line in report.lines().filter(|l| l.trim_end().ends_with(": UnboundLocalError")) {
        let Some((path, n)) =
            line.trim().rsplit_once(": UnboundLocalError").and_then(|(p, _)| p.rsplit_once(':'))
        else {
            continue;
        };
        let Ok(n) = n.parse::<usize>() else { continue };
        let Some(c) = changes.iter().find(|c| c.path == path) else { continue };
        let Some(text) = c.after.as_deref().map(String::from_utf8_lossy) else { continue };
        let lines: Vec<&str> = text.lines().collect();
        let Some(read) = n.checked_sub(1).and_then(|k| lines.get(k)) else { continue };
        let deep = indent(read);
        let below = lines[n..]
            .iter()
            .zip(n + 1..)
            .take_while(|(l, _)| l.trim().is_empty() || indent(l) >= deep);
        let Some((bound, m)) = below.into_iter().find(|(l, _)| binds(l.trim(), name)) else {
            continue;
        };
        out.push_str(&format!(
            "\nIn {path}, line {n}, `{}` reads {name}, and line {m} below it, `{}`, binds \
             {name}: a name bound anywhere in a function is local to all of it, so line {n} \
             reads a {name} that does not exist yet. Move line {n} below line {m}.\n",
            read.trim(),
            bound.trim()
        ));
    }
    out
}

/// How far a line is indented.
fn indent(line: &str) -> usize {
    line.len() - line.trim_start().len()
}

/// Whether a line binds `name`: `name = ...`, `name, x = ...`,
/// `for name in`, or `as name`.
fn binds(code: &str, name: &str) -> bool {
    let word = |s: &str| s.trim() == name;
    let assigned = code.split_once(" = ").is_some_and(|(left, _)| left.split(',').any(word));
    let looped = code
        .strip_prefix("for ")
        .and_then(|r| r.split_once(" in "))
        .is_some_and(|(l, _)| l.split(',').any(word));
    let named = code
        .split(" as ")
        .skip(1)
        .any(|r| word(r.trim_end_matches(':').split([',', ')']).next().unwrap_or("")));
    assigned || looped || named
}
