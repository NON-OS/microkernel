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
//! A Python server bound twice. socketserver.TCPServer and the servers
//! built on it, HTTPServer among them, bind and listen when they are made;
//! a call of server_bind() after that binds the same socket again and
//! fails with "[Errno 22] Invalid argument", an error raised inside the
//! standard library (benchmark project 42-todo-api, attempts five and six
//! of a later run, which were told only that the error repeated). When the
//! report holds that error, the first written line that calls server_bind
//! is named. The files of the coder are read as text, never run.

use crate::tree::Change;

/// The error a second bind of one socket raises, as a test report quotes it.
const AGAIN: &str = "[Errno 22] Invalid argument";

/// The first line of a written Python file that calls server_bind, as a
/// sentence for the next attempt, when the report holds the error a second
/// bind raises; nothing otherwise.
pub fn bound(changes: &[Change], report: &str) -> String {
    if !report.contains(AGAIN) {
        return String::new();
    }
    let calls = changes.iter().filter(|c| c.path.ends_with(".py")).find_map(|c| {
        let text = String::from_utf8_lossy(c.after.as_deref()?);
        let mut lines = text.lines().map(str::trim).zip(1..);
        let (code, n) = lines.find(|(l, _)| l.contains(".server_bind()") && !l.starts_with('#'))?;
        Some((c, code.to_string(), n))
    });
    let Some((c, code, n)) = calls else { return String::new() };
    format!(
        "\nIn {}, line {n}, `{code}` binds the server a second time: socketserver.TCPServer \
         and HTTPServer bind and listen when they are made, so this bind fails with {AGAIN}. \
         Drop that call. Make the server with port 0, then read the port it was given from \
         server_address[1] of that server.\n",
        c.path
    )
}
