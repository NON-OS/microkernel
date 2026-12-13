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
//! A route compared with self.path, which holds the query of the request
//! too: `if self.path == '/messages':` misses GET /messages?since=1, and
//! the handler answers 404 to a route it serves (benchmark project
//! 45-message-board: every test after the first asked with a query and
//! got 404, and no note named the line). When the log of a report shows
//! a request with a query answered 404, each written line that compares
//! self.path with its route is named. The files of the coder are read as
//! text, never run.

use crate::tree::Change;

/// Each written Python line that compares self.path with the route of a
/// request with a query the log of the report shows answered 404, as a
/// sentence for the next attempt; nothing otherwise.
pub fn routed(changes: &[Change], report: &str) -> String {
    let mut out = String::new();
    let Some((method, full)) = report.lines().find_map(missed) else { return out };
    let route = full.split('?').next().unwrap_or(full);
    let compares = [format!("self.path == '{route}'"), format!("self.path == \"{route}\"")];
    for c in changes.iter().filter(|c| c.path.ends_with(".py")) {
        let Some(after) = c.after.as_deref() else { continue };
        let text = String::from_utf8_lossy(after);
        for (code, n) in text.lines().map(str::trim).zip(1..) {
            if code.starts_with('#') || !compares.iter().any(|p| code.contains(p.as_str())) {
                continue;
            }
            out.push_str(&format!(
                "\nIn {}, line {n}, `{code}` compares self.path, which holds the query \
                 too: for {method} {full} self.path is '{full}', not '{route}', so the \
                 handler answered 404. Compare urllib.parse.urlsplit(self.path).path with \
                 the route, and read the query from urlsplit(self.path).query.\n",
                c.path
            ));
        }
    }
    out
}

/// The method and path of a request with a query that a server log line
/// shows answered 404: `"GET /messages?since=1 HTTP/1.1" 404 -`.
fn missed(line: &str) -> Option<(&str, &str)> {
    let (_, asked) = line.split_once('"')?;
    let (request, after) = asked.split_once('"')?;
    if !after.trim_start().starts_with("404") {
        return None;
    }
    let mut words = request.split(' ');
    let (method, path) = (words.next()?, words.next()?);
    path.contains('?').then_some((method, path))
}
