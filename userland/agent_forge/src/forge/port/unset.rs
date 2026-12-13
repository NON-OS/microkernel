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

//! A server attribute a handler reads and no written line sets. Python
//! says "'TCPServer' object has no attribute 'next_id'" from a request
//! thread, and the test sees only a closed connection (benchmark project
//! 48-notes-api, attempt six: the handler read self.server.next_id, and
//! start_server never set it). The line that reads it, from the traceback,
//! is named, and the attribute asked for where the server is made. A set
//! on `self` in a class that is no server counts for nothing: the same
//! project, attempt six of a later run, kept next_id on a NotesServer
//! wrapper that made the TCPServer, and was told nothing. The files of
//! the coder are read as text, never run.

use super::unended::written;
use crate::tree::Change;

const MARK: &str = " object has no attribute '";

/// The path and line of a frame of a traceback: `File "x", line 23, in f`.
fn traced(line: &str) -> Option<(&str, usize)> {
    let (path, rest) = line.trim().strip_prefix("File \"")?.split_once("\", line ")?;
    let (n, _) = rest.split_once(", in ")?;
    Some((path, n.parse().ok()?))
}

/// Whether a line of code sets `name`, on an object or as a name of its own.
fn sets(code: &str, name: &str) -> bool {
    let code = code.trim();
    let set =
        |rest: &str| rest.starts_with(" = ") || rest.starts_with(": ") || rest.starts_with("=");
    code.match_indices(name).any(|(at, _)| {
        let before = &code[..at];
        let rest = &code[at + name.len()..];
        (before.is_empty() || before.ends_with('.')) && set(rest) && !rest.starts_with("==")
    })
}

/// The class, when the first line of `text` that sets `name` sets it on
/// `self` in a class with no server among its bases.
fn wrapper(text: &str, name: &str) -> Option<String> {
    let lines: Vec<&str> = text.lines().collect();
    let k = lines.iter().position(|l| sets(l, name))?;
    lines[k].trim().starts_with(&format!("self.{name}")).then_some(())?;
    let class = lines[..k].iter().rev().find_map(|l| l.strip_prefix("class "))?;
    let (class, bases) = class.split_once('(').unwrap_or((class.trim_end_matches(':'), ""));
    (!bases.contains("Server")).then(|| class.trim().to_string())
}

/// For each attribute the report says a server lacks, read at a line of a
/// written file as server.<name> and set by no written line, a sentence
/// for the next attempt.
pub fn unset(changes: &[Change], report: &str) -> String {
    let lines: Vec<&str> = report.lines().collect();
    let mut out = String::new();
    for (k, line) in lines.iter().enumerate() {
        let Some((_, rest)) = line.split_once(MARK) else { continue };
        let Some((name, _)) = rest.split_once('\'') else { continue };
        let read = format!("server.{name}");
        let at = lines[..k].iter().rev().filter_map(|l| traced(l)).find_map(|(path, n)| {
            written(changes, path, n).filter(|(_, code)| code.contains(&read)).map(|w| (w, n))
        });
        let Some(((c, code), n)) = at else { continue };
        let py = changes.iter().filter(|c| c.path.ends_with(".py"));
        let texts: Vec<String> = py
            .filter_map(|c| c.after.as_deref())
            .map(|t| String::from_utf8_lossy(t).into())
            .collect();
        let wrapper = texts.iter().find_map(|t| wrapper(t, name));
        if wrapper.is_none() && texts.iter().any(|t| t.lines().any(|l| sets(l, name))) {
            continue;
        }
        let why = match wrapper {
            Some(class) => format!(
                "the attempt sets self.{name} on {class}, a class of its own, not on the \
                 server, and self.server in a handler is the server socketserver made"
            ),
            None => format!("no line the attempt wrote sets {name}, so the server has none"),
        };
        let note = format!(
            "\n{}, line {n}, reads `{code}`, and {why}. Set server.{name} = ... once where the \
             server is made, before it serves.\n",
            c.path
        );
        if !out.contains(&note) {
            out.push_str(&note);
        }
    }
    out
}
