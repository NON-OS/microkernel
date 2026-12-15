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
//! wrapper that made the TCPServer, and was told nothing. Nor does a set
//! on a name bound to the handler class: 45-message-board, attempt four,
//! wrote `server = MessageHandler` and `server.messages = []`. Nor does a
//! keyword of a call bound to a name: 42-todo-api, attempts five and six of
//! a later run, wrote `server = SimpleNamespace(todos={}, next_id=1)` and,
//! told that no line set next_id, wrote it again. The files of the coder
//! are read as text, never run.

mod kept;

use super::unended::written;
use crate::tree::Change;
use kept::{aliased, keyword, sets, wrapper};

const MARK: &str = " object has no attribute '";

/// The path and line of a frame of a traceback: `File "x", line 23, in f`.
fn traced(line: &str) -> Option<(&str, usize)> {
    let (path, rest) = line.trim().strip_prefix("File \"")?.split_once("\", line ")?;
    let (n, _) = rest.split_once(", in ")?;
    Some((path, n.parse().ok()?))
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
        let alias = texts.iter().find_map(|t| aliased(t, name));
        let passed = texts.iter().find_map(|t| keyword(t, name));
        let set = texts.iter().any(|t| t.lines().any(|l| sets(l, name)));
        let made = format!("Set server.{name} = ... once where the server is made");
        let returned =
            format!("Set httpd.{name} = ... on what the server call returns, once it is made");
        let (why, how) = match (wrapper, alias, passed) {
            (Some(class), _, _) => (
                format!(
                    "the attempt sets self.{name} on {class}, a class of its own, not on \
                     the server, and self.server in a handler is the server socketserver made"
                ),
                made,
            ),
            (None, Some((var, class)), _) => (
                format!(
                    "the attempt sets {var}.{name}, and {var} is {class}, the class of the \
                     handler, not the server socketserver made, which self.server is"
                ),
                returned,
            ),
            (None, None, _) if set => continue,
            (None, None, Some((var, call))) => (
                format!(
                    "the attempt passes {name}= to {call} as {var}, and {var} is not the \
                     server socketserver made, which self.server is"
                ),
                returned,
            ),
            (None, None, None) => {
                (format!("no line the attempt wrote sets {name}, so the server has none"), made)
            }
        };
        let note = format!(
            "\n{}, line {n}, reads `{code}`, and {why}. {how}, before it serves.\n",
            c.path
        );
        if !out.contains(&note) {
            out.push_str(&note);
        }
    }
    out
}
