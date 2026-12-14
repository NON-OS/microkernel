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

//! A status sent with no end to its headers. send_response only puts the
//! status line in a buffer, and end_headers sends it: a handler that ends
//! with no end_headers closes the connection with nothing sent, the server
//! log shows the status, and the client sees the connection closed with no
//! answer (benchmark project 42-todo-api, attempts five and six: DELETE
//! answered send_response(204) alone, logged as 204, and the test failed
//! with RemoteDisconnected that named no line). When a failed test saw the
//! connection closed so, each send_response in a do_ method with no
//! end_headers after it in its block is named. The files of the coder are
//! read as text, never run.

use super::indent;
use crate::tree::Change;

/// What the client says of a connection closed with no answer.
const CLOSED: &str = "Remote end closed connection without response";

/// Each written send_response a request handler ends with no end_headers
/// after it, when a failed test saw the connection closed with no answer.
pub fn unsent(changes: &[Change], report: &str) -> String {
    let mut out = String::new();
    if !report.contains(CLOSED) {
        return out;
    }
    for c in changes.iter().filter(|c| c.path.ends_with(".py") && !c.path.starts_with("tests/")) {
        let Some(text) = c.after.as_deref().map(String::from_utf8_lossy) else { continue };
        let lines: Vec<&str> = text.lines().collect();
        for (k, line) in lines.iter().enumerate() {
            let code = line.trim();
            if !code.starts_with("self.send_response(") || ended(&lines, k) {
                continue;
            }
            let Some(method) = handler(&lines, k) else { continue };
            out.push_str(&format!(
                "\nIn {}, line {}: `{code}` in {method} has no self.end_headers() after it, so \
                 the status stays in the buffer and the connection closes with nothing sent: \
                 the server logs the status and the client sees the connection closed with no \
                 answer. Call self.end_headers() after the headers of every answer, one with no \
                 body, as 204, too.\n",
                c.path,
                k + 1
            ));
        }
    }
    out
}

/// Whether a line of the block of line `k`, after it, ends the headers.
fn ended(lines: &[&str], k: usize) -> bool {
    let depth = indent(lines[k]);
    (lines[k + 1..].iter())
        .filter(|l| !l.trim().is_empty())
        .take_while(|l| indent(l) >= depth)
        .any(|l| l.contains("end_headers()"))
}

/// The name of the method line `k` is in, when it is a do_ method of a
/// request handler.
pub(super) fn handler<'a>(lines: &[&'a str], k: usize) -> Option<&'a str> {
    let depth = indent(lines[k]);
    let def = (lines[..k].iter().rev())
        .find(|l| indent(l) < depth && l.trim_start().starts_with("def "))?;
    let name = def.trim_start().strip_prefix("def ")?.split('(').next()?;
    name.starts_with("do_").then_some(name)
}
