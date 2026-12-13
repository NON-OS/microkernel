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

//! A Python function whose port defaults to 0, which binds a server to that
//! port and returns the port it was given: `def start_server(port=0)`,
//! `bind(("127.0.0.1", port))`, `return port, stop`. Port 0 asks the system
//! for any free port, so the caller is told port 0 and the test fails with
//! "Connection refused", an error that names no line of the code.
//! Benchmark project 44-line-server spent three attempts this way. The files
//! of the coder are read as text, never run.

mod answered;
mod bound;
mod owned;
mod paged;
mod parts;
mod queried;
mod routed;
mod shaped;
mod status;
mod stream;
mod unended;
mod unreturned;
mod unset;

use super::closed::{indent, names, returned};
use crate::tree::Change;

pub use answered::answered;
pub use owned::owned;
pub use unended::unended;
pub use unreturned::unreturned;
pub use unset::unset;

/// The notes of the checks on a web server the report reaches: an error
/// page of send_error, a second bind, a query split by hand, a route
/// compared with a path that holds a query, a path read one place off, a
/// socket whose every recv is one message, a 404 a client raises as
/// HTTPError and a request JSON parsed into no object.
pub fn served(changes: &[Change], report: &str) -> String {
    let (page, bind) = (paged::paged(changes, report), bound::bound(changes, report));
    let (query, split) = (queried::queried(changes, report), parts::parts(changes, report));
    let (lines, found) = (stream::stream(changes, report), status::status(changes, report));
    let routes = routed::routed(changes, report);
    page + &bind + &query + &routes + &split + &lines + &found + &shaped::shaped(changes, report)
}

/// Each such return in the written Python files, as a sentence for the
/// next attempt; nothing when there is none.
pub fn unread(changes: &[Change]) -> String {
    let mut out = String::new();
    for c in changes.iter().filter(|c| c.path.ends_with(".py")) {
        let Some(text) = c.after.as_deref().map(String::from_utf8_lossy) else { continue };
        for (name, line) in told_zero(&text) {
            out.push_str(&format!(
                "\nIn {}, line {line} returns {name}, which is 0 when the caller asks for \
                 any port: the server is bound to the port the system chose, not to 0. \
                 Read that port from the bound socket (getsockname()[1], or \
                 server_address[1] of a socketserver) and return it.\n",
                c.path
            ));
        }
    }
    out
}

/// (name, line) for each function with a parameter `name=0` that binds a
/// server to `name`, never sets `name` from the bound address, and returns
/// `name`; the line is that of the first such return.
fn told_zero(text: &str) -> Vec<(String, usize)> {
    let lines: Vec<&str> = text.lines().collect();
    let mut found = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        let Some(name) = zero(line) else { continue };
        let depth = indent(line);
        let (mut bound, mut read, mut ret) = (false, false, None);
        for (k, l) in lines.iter().enumerate().skip(i + 1) {
            let code = l.trim();
            if code.is_empty() || code.starts_with('#') {
                continue;
            }
            if indent(l) <= depth {
                break;
            }
            bound |= (code.contains("bind(") || code.contains("Server(")) && names(code, &name);
            let set = code.split_once('=').is_some_and(|(to, from)| {
                names(to, &name) && (from.contains("getsockname") || from.contains("_address"))
            });
            read |= set;
            if ret.is_none() && returned(code, &name) {
                ret = Some(k + 1);
            }
        }
        if let (true, false, Some(at)) = (bound, read, ret) {
            found.push((name, at));
        }
    }
    found
}

/// The parameter of a `def` line whose default is 0, when it has one.
fn zero(line: &str) -> Option<String> {
    let code = line.trim();
    let code = code.strip_prefix("async ").unwrap_or(code).strip_prefix("def ")?;
    let params = code.split_once('(')?.1.rsplit_once(')')?.0;
    params.split(',').find_map(|p| {
        let (name, default) = p.split_once('=')?;
        let name = name.split(':').next()?.trim();
        (default.trim() == "0" && !name.is_empty()).then(|| name.to_string())
    })
}
