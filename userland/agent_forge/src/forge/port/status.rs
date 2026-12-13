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
//! holds that error, the first written line that calls raise_for_status
//! is named. The files of the coder are read as text, never run.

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
        let mut lines = text.lines().map(str::trim).zip(1..);
        let (code, n) =
            lines.find(|(l, _)| l.contains(".raise_for_status()") && !l.starts_with('#'))?;
        Some((c, code.to_string(), n))
    });
    let Some((c, code, n)) = calls else { return String::new() };
    format!(
        "\nIn {}, line {n}, `{code}` turns the 404 of a missing key into HTTPError, the \
         error the test got. A 404 is an answer here: test response.status_code == 404 \
         before that call and give what the failed test asks for a missing key, as \
         `raise KeyError(key)` in get or `return False` in delete.\n",
        c.path
    )
}
