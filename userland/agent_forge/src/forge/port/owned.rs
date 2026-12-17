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
//! A request handler whose __init__ sets self.server itself. The server
//! makes each handler as Handler(request, client_address, server), and the
//! __init__ of its base sets self.server from the third and answers the
//! request; an __init__ of its own that takes the server first and sets
//! self.server hands the handler the socket of the request in its place
//! (benchmark project 48-notes-api, attempt two of a later run, which was
//! told instead that self.server starts again on every request; attempt
//! five of a third run set it with its type named, and attempt six was
//! told only the AttributeError the server then raised). The note says to
//! delete that __init__: told to rewrite it, 43-url-shortener rewrote it
//! wrong in three attempts running, with its data already on the server.
//! Data the __init__ sets on self after that of its base comes too late,
//! as the base has answered the request by then (41-kv-store, attempts
//! five and six of a later run, which were told nothing). The files of the
//! coder are read as text, never run.

use super::super::closed::indent;
use super::super::handler::{assigned, handler};
use crate::tree::Change;

/// Each line of the __init__ of a handler in a written Python file that
/// sets self.server, and the first that sets data on self after the
/// __init__ of the base, as a sentence for the next attempt.
pub fn owned(changes: &[Change]) -> String {
    let mut out = String::new();
    for c in changes.iter().filter(|c| c.path.ends_with(".py")) {
        let Some(text) = c.after.as_deref().map(String::from_utf8_lossy) else { continue };
        let (mut class, mut init, mut based) = (None, None, false);
        for (k, line) in text.lines().enumerate() {
            let (code, d) = (line.trim(), indent(line));
            if code.is_empty() || code.starts_with('#') {
                continue;
            }
            class = class.filter(|(_, at)| d > *at);
            init = init.filter(|at| d > *at);
            if let Some(name) = handler(line) {
                class = Some((name, d));
            } else if class.is_some() && code.starts_with("def __init__(") {
                (init, based) = (Some(d), false);
            } else if code.contains("__init__(") {
                based = true;
            } else if let (Some((name, _)), true, Some(set)) =
                (&class, init.is_some() && based, late(code))
            {
                based = false;
                out.push_str(&format!(
                    "\nIn {}, line {}: the __init__ of {name} sets self.{set} after the \
                     __init__ of its base, which reads and answers the whole request before it \
                     returns: do_GET and the like have run by then and found no self.{set}. Set \
                     no data on self in __init__: set server.{set} = ... once where the server \
                     is made, and read self.server.{set} in do_GET and the like.\n",
                    c.path,
                    k + 1
                ));
            } else if let (Some((name, _)), Some(_), true) = (&class, init, sets(code)) {
                out.push_str(&format!(
                    "\nIn {}, line {}: the __init__ of {name} sets self.server itself. The \
                     server makes each handler as {name}(request, client_address, server), and \
                     the __init__ of its base sets self.server from the third and answers the \
                     request. Delete the __init__ of {name} whole, as the base does all it \
                     needs, and keep data on the server where it is made.\n",
                    c.path,
                    k + 1
                ));
            }
        }
    }
    out
}

/// The attribute but server a line of code sets on self.
fn late(code: &str) -> Option<&str> {
    assigned(code.strip_prefix("self.")?).filter(|name| *name != "server")
}

/// Whether a line of code sets self.server, not one of its attributes,
/// with a type named or not, as `self.server: NotesServer = server`.
fn sets(code: &str) -> bool {
    let rest = code.strip_prefix("self.server").map(str::trim_start);
    let rest =
        rest.map(|r| r.strip_prefix(':').and_then(|t| t.find('=').map(|i| &t[i..])).unwrap_or(r));
    rest.is_some_and(|r| r.starts_with('=') && !r.starts_with("=="))
}
