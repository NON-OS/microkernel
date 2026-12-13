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
//! A Python handler that answers an error with send_error. http.server
//! puts the message, JSON or not, inside an HTML page titled "Error
//! response", so a test that reads the body as JSON fails with "Expecting
//! value" and no line of the code is named (benchmark project 42-todo-api,
//! attempt three: send_error(400, json.dumps({...}))). When the report
//! holds that page, the first written line that calls send_error is named.
//! The files of the coder are read as text, never run.

use crate::tree::Change;

/// What the page send_error writes holds, as a test report quotes it.
const PAGE: &str = "Error response</";

/// The first line of a written Python file that calls send_error, as a
/// sentence for the next attempt, when the report holds the page it
/// writes; nothing otherwise.
pub fn paged(changes: &[Change], report: &str) -> String {
    if !report.contains(PAGE) {
        return String::new();
    }
    let calls = changes.iter().filter(|c| c.path.ends_with(".py")).find_map(|c| {
        let text = String::from_utf8_lossy(c.after.as_deref()?);
        let mut lines = text.lines().map(str::trim).zip(1..);
        let (code, n) = lines.find(|(l, _)| l.contains("send_error(") && !l.starts_with('#'))?;
        Some((c, code.to_string(), n))
    });
    let Some((c, code, n)) = calls else { return String::new() };
    format!(
        "\nIn {}, line {n}, `{code}` answers with an HTML page that holds the message, not \
         with JSON, so the test cannot read the body as JSON. Send each error as JSON \
         yourself: self.send_response(status), self.send_header(\"Content-Type\", \
         \"application/json\"), self.end_headers(), and \
         self.wfile.write(json.dumps({{\"error\": ...}}).encode()), in place of every \
         send_error.\n",
        c.path
    )
}
