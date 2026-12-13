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
//! A query string split by hand. A handler that reads the query of a URL
//! as `query.split('&')` and then each part as `part.split('=')` breaks on
//! the first request with no query, since an empty string split by '&'
//! is one empty part with no '=' in it (benchmark project
//! 45-message-board, attempts five and six of a later run, which raised
//! ValueError from `dict(param.split('=', 1) for param in
//! query.split('&'))` and were told only the line). When a test traceback
//! runs through such a line, it is named with the parse of the standard
//! library. The files of the coder are read as text, never run.

use crate::tree::Change;

/// Each written line that splits a query by '&' and that a
/// traceback of the report runs through, as a sentence for the next
/// attempt; nothing otherwise.
pub fn queried(changes: &[Change], report: &str) -> String {
    let mut out = String::new();
    for c in changes {
        let Some(after) = c.after.as_deref() else { continue };
        let text = String::from_utf8_lossy(after);
        for (code, n) in text.lines().map(str::trim).zip(1..) {
            let split = code.contains("split('&')") || code.contains("split(\"&\")");
            if !split || !report.contains(&format!("{}\", line {n},", c.path)) {
                continue;
            }
            out.push_str(&format!(
                "\nIn {}, line {n}, `{code}` parses the query by hand: with no query the \
                 string is empty, and ''.split('&') is [''], one part with no '='. Parse it \
                 with the standard library: url = urllib.parse.urlsplit(self.path), compare \
                 url.path, not self.path, with the route, since self.path holds the query \
                 too, and read params = urllib.parse.parse_qs(url.query), where each value \
                 is a list: params.get(\"since\", [\"0\"])[0].\n",
                c.path
            ));
        }
    }
    out
}
