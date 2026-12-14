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
//! A request body read by the length the request gives, read by index:
//! `int(self.headers['Content-Length'])`. A request sent with no body
//! has no Content-Length, so the index gives None and the read fails; a
//! handler that catches it answers 400 to a request it serves (benchmark
//! project 46-counter-service: POST /counters/hits/incr with no body,
//! where by defaults to 1, answered 400 and no note named the line). When
//! the locals of a failed test show a request sent with no body, each
//! written line that reads Content-Length by index is named. The files of
//! the coder are read as text, never run.

use crate::tree::Change;

/// Each written Python line that reads Content-Length by index, when a
/// failed test sent a request with no body; nothing otherwise.
pub fn bodiless(changes: &[Change], report: &str) -> String {
    let mut out = String::new();
    let Some((method, path)) = sent(report) else { return out };
    let reads = ["self.headers['Content-Length']", "self.headers[\"Content-Length\"]"];
    for c in changes.iter().filter(|c| c.path.ends_with(".py") && !c.path.starts_with("tests/")) {
        let Some(after) = c.after.as_deref() else { continue };
        let text = String::from_utf8_lossy(after);
        for (code, n) in text.lines().map(str::trim).zip(1..) {
            if code.starts_with('#') || !reads.iter().any(|r| code.contains(r)) {
                continue;
            }
            out.push_str(&format!(
                "\nIn {}, line {n}, `{code}` reads the Content-Length header by index, but the \
                 test sent {method} {path} with no body, so the request has no Content-Length \
                 and the read fails. Read int(self.headers.get('Content-Length', 0)), and take \
                 an empty body as {{}} so that its defaults apply.\n",
                c.path
            ));
        }
    }
    out
}

/// The method and path of a request a failed test sent with no body, from
/// the locals of its frame, which pytest lists by name: `body = None`,
/// then `method` and `path` among the locals after it.
fn sent(report: &str) -> Option<(&str, &str)> {
    let lines: Vec<&str> = report.lines().collect();
    let at = lines.iter().position(|l| local(l) == Some(("body", "None")))?;
    let near = &lines[at..lines.len().min(at + 12)];
    let value = |key| near.iter().find_map(|l| local(l).filter(|(k, _)| *k == key));
    let method = value("method")?.1.trim_matches('\'');
    let path = value("path")?.1.trim_matches('\'');
    ["POST", "PUT", "PATCH"].contains(&method).then_some((method, path))
}

/// A local of a pytest frame, `name       = value`, as its name and value.
fn local(line: &str) -> Option<(&str, &str)> {
    let (name, value) = line.trim().split_once(" = ")?;
    Some((name.trim(), value.trim()))
}
