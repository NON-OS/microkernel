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
//! A Python client that calls raise_for_status where a test reads a 404
//! as an answer. raise_for_status turns every 4xx into HTTPError, so a
//! missing key leaves the client as that error and not as what the test
//! asked for, a KeyError from get or False from delete: benchmark project
//! 41-kv-store, attempts five and six of a later run, failed with
//! "HTTPError: 404 Client Error" and only moved the call. When the report
//! holds that error, the call a frame of the report names is named, with
//! its function; with no such frame, the first written line that calls
//! raise_for_status. A later run named line 9, the call in put, while the
//! frame of the failure was line 14, in get. The files of the coder are
//! read as text, never run.

use crate::tree::Change;

/// The error requests raises for a 404, as a test report quotes it.
const MISSING: &str = "HTTPError: 404";

/// The first line of a written Python file that calls raise_for_status,
/// as a sentence for the next attempt, when the report holds the error it
/// raises for a 404; nothing otherwise.
pub fn status(changes: &[Change], report: &str) -> String {
    if !report.contains(MISSING) {
        return String::new();
    }
    let calls = changes.iter().filter(|c| c.path.ends_with(".py")).find_map(|c| {
        let text = String::from_utf8_lossy(c.after.as_deref()?);
        let lines: Vec<&str> = text.lines().map(str::trim).collect();
        let call = |n: usize| lines.get(n.wrapping_sub(1)).filter(|l| calls_it(l)).is_some();
        let framed = framed(report, &c.path).find(|(n, _)| call(*n));
        let first = || lines.iter().position(|l| calls_it(l)).map(|k| (k + 1, String::new()));
        let (n, func) = framed.or_else(first)?;
        Some((c, lines[n - 1].to_string(), n, func))
    });
    let Some((c, code, n, func)) = calls else { return String::new() };
    let within = if func.is_empty() { String::new() } else { format!(" in {func}") };
    format!(
        "\nIn {}, line {n}{within}, `{code}` turns the 404 of a missing key into HTTPError, the \
         error the test got. A 404 is an answer here: test response.status_code == 404 \
         before that call and give what the failed test asks for a missing key, as \
         `raise KeyError(key)` in get or `return False` in delete.\n",
        c.path
    )
}

/// Whether a line of code calls raise_for_status.
fn calls_it(line: &str) -> bool {
    line.contains(".raise_for_status()") && !line.starts_with('#')
}

/// The (line, function) of each frame of the report in `path`, as pytest
/// writes one: `src/kvstore/client.py:14: in get`.
fn framed<'a>(report: &'a str, path: &'a str) -> impl Iterator<Item = (usize, String)> + 'a {
    report.lines().filter_map(move |l| {
        let (n, func) = l.strip_prefix(path)?.strip_prefix(':')?.split_once(": in ")?;
        Some((n.parse().ok()?, func.to_string()))
    })
}
