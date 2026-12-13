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
//! told instead that self.server starts again on every request). The files
//! of the coder are read as text, never run.

use super::super::closed::indent;
use super::super::handler::handler;
use crate::tree::Change;

/// Each line of the __init__ of a handler in a written Python file that
/// sets self.server, as a sentence for the next attempt.
pub fn owned(changes: &[Change]) -> String {
    let mut out = String::new();
    for c in changes.iter().filter(|c| c.path.ends_with(".py")) {
        let Some(text) = c.after.as_deref().map(String::from_utf8_lossy) else { continue };
        let (mut class, mut init) = (None, None);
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
                init = Some(d);
            } else if let (Some((name, _)), Some(_), true) = (&class, init, sets(code)) {
                out.push_str(&format!(
                    "\nIn {}, line {}: the __init__ of {name} sets self.server itself. The \
                     server makes each handler as {name}(request, client_address, server), and \
                     the __init__ of its base sets self.server from the third and answers the \
                     request. Take (self, *args, **kwargs), pass them on to the __init__ of the \
                     base, and set no self.server: keep data on the server where it is made.\n",
                    c.path,
                    k + 1
                ));
            }
        }
    }
    out
}

/// Whether a line of code sets self.server, not one of its attributes.
fn sets(code: &str) -> bool {
    let rest = code.strip_prefix("self.server").map(str::trim_start);
    rest.is_some_and(|r| r.starts_with('=') && !r.starts_with("=="))
}
