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
//! A request handler made with the server handed to it a second time. The
//! server makes each handler itself as Handler(request, client_address,
//! server), so a factory that adds `server=` to that call, as
//! `lambda *args, **kwargs: TodoHandler(*args, server=server, **kwargs)`,
//! names the argument twice, and every request fails before it is read:
//! benchmark project 42-todo-api, attempts four and five of a tier 5 run,
//! where the test saw only the connection closed. Named when the report
//! holds the TypeError of that call. The files of the coder are read as
//! text, never run.

use super::super::handler::handler;
use crate::tree::Change;

/// The error Python gives that call.
const TWICE: &str = "got multiple values for argument 'server'";

/// Each written Python line that makes a handler class with `server=`, as
/// a note, when the report holds that error; nothing otherwise.
pub fn handed(changes: &[Change], report: &str) -> String {
    if !report.contains(TWICE) {
        return String::new();
    }
    let mut out = String::new();
    for c in changes.iter().filter(|c| c.path.ends_with(".py")) {
        let Some(text) = c.after.as_deref().map(String::from_utf8_lossy) else { continue };
        let classes: Vec<String> = text.lines().filter_map(handler).collect();
        for (code, n) in text.lines().map(str::trim).zip(1..) {
            if !code.contains("server=") {
                continue;
            }
            let Some(class) = classes.iter().find(|k| code.contains(&format!("{k}("))) else {
                continue;
            };
            out.push_str(&format!(
                "\nIn {}, line {n}, `{code}` hands server to {class} a second time: the \
                 server makes each {class} itself, as {class}(request, client_address, \
                 server), so the handler has it already as self.server, and Python refuses \
                 the call ({TWICE}) on every request. Give the server the class alone, as \
                 ThreadingHTTPServer((\"127.0.0.1\", port), {class}), and keep the data on \
                 that server: set it there once after the server is made, as httpd.store = \
                 {{}}, and read self.server.store in {class}.\n",
                c.path
            ));
        }
    }
    out
}
