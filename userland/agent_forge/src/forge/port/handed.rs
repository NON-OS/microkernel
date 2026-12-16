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
//! A request handler made with more than the server gives it. The server
//! makes each handler itself as Handler(request, client_address, server),
//! so a factory that adds `server=` to that call, as
//! `lambda *args, **kwargs: TodoHandler(*args, server=server, **kwargs)`,
//! names the argument twice, and every request fails before it is read:
//! benchmark project 42-todo-api, attempts four and five of a tier 5 run,
//! where the test saw only the connection closed. A factory that puts an
//! argument before the three, as `NotesHandler(self, *args, **kwargs)`,
//! fails the same way, with one positional argument too many: 48-notes-api,
//! attempts five to seven of a later run, each told only that the line
//! raised. A start_server that makes the handler itself, as
//! `server = MessageHandler()`, gets none of the three: 45-message-board,
//! attempt three of a later run, told nothing. A handler whose __init__
//! passes `server=` on to the __init__ of its base names it twice as well:
//! 43-url-shortener, attempt five of a later run, and the attempt after it
//! was told nothing. Named when the report holds the TypeError of that
//! call. The files of the coder are read as text, never run.

use super::super::handler::handler;
use crate::tree::Change;

/// The error Python gives a call that names `server=` again.
const TWICE: &str = "got multiple values for argument 'server'";

/// The error Python gives a call with an argument more than the three.
const MANY: &str = "BaseRequestHandler.__init__() takes 4 positional arguments";

/// The error Python gives a call with none of the three.
const NONE: &str = "BaseRequestHandler.__init__() missing 3 required positional arguments";

/// Each written Python line that makes a handler class with more than the
/// server gives it, as a note, when the report holds the error of that
/// call; nothing otherwise.
pub fn handed(changes: &[Change], report: &str) -> String {
    let many = report.lines().find_map(|l| Some(&l[l.find(MANY)?..]));
    let (twice, none) = (report.contains(TWICE), report.contains(NONE));
    let mut out = String::new();
    for c in changes.iter().filter(|c| c.path.ends_with(".py")) {
        let Some(text) = c.after.as_deref().map(String::from_utf8_lossy) else { continue };
        let classes: Vec<String> = text.lines().filter_map(handler).collect();
        let mut inside = None;
        for (line, n) in text.lines().zip(1..) {
            let code = line.trim();
            if line.starts_with("class ") {
                inside = handler(line);
            }
            if let Some(class) = inside.as_ref().filter(|_| twice && passes(code)) {
                out.push_str(&format!(
                    "\nIn {}, line {n}, `{code}` hands server to the __init__ of the base of \
                     {class} a second time ({TWICE}): the server makes each {class} as \
                     {class}(request, client_address, server), so *args holds the server \
                     already. Pass on what the server gives and nothing more, as \
                     super().__init__(*args, **kwargs), and read the data from self.server.\n",
                    c.path
                ));
            }
            let Some(class) = classes.iter().find(|k| code.contains(&format!("{k}("))) else {
                continue;
            };
            let given = match (twice && code.contains("server="), many) {
                (true, _) => format!("hands server to {class} a second time ({TWICE}): the"),
                (false, Some(error)) => match before(code, class) {
                    Some(arg) => format!("hands {arg} to {class} before the three ({error}): the"),
                    None => continue,
                },
                (false, None) if none && code.contains(&format!("{class}()")) => {
                    format!("makes a {class} itself, with none of the three ({NONE}): the")
                }
                (false, None) => continue,
            };
            out.push_str(&format!(
                "\nIn {}, line {n}, `{code}` {given} server makes each {class} itself, as \
                 {class}(request, client_address, server), so the handler has the server \
                 already as self.server, and Python refuses the call. Give \
                 the server the class alone, as ThreadingHTTPServer((\"127.0.0.1\", port), \
                 {class}), and keep the data on that server: set it there once after the \
                 server is made, as httpd.store = {{}}, and read self.server.store in {class}.\n",
                c.path
            ));
        }
    }
    out
}

/// What a call of `class` hands it before the `*args` of the server.
fn before<'a>(code: &'a str, class: &str) -> Option<&'a str> {
    let (_, args) = code.split_once(&format!("{class}("))?;
    let (first, _) = args.split_once('*')?;
    let first = first.trim().trim_end_matches(',').trim();
    (!first.is_empty()).then_some(first)
}

/// Whether a line passes `server=` on to the __init__ of the base.
fn passes(code: &str) -> bool {
    code.starts_with("super().__init__(") && code.contains("server=")
}
