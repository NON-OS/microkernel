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
//! A stop handed back as the join of the thread that serves: `return
//! port, thread.join`. The test calls it at its teardown and waits for a
//! thread that runs serve_forever, which ends only once the server is
//! shut down, so the teardown hangs with no frame of a written file in
//! its stack (benchmark project 46-counter-service, attempt two of a later
//! run, told nothing of it). When a hung report shows a test frame that
//! called join while a thread served, each written line that returns a
//! join uncalled is named.

use super::super::unended::frame;
use crate::tree::Change;

/// Each written Python line that returns the join of a thread uncalled,
/// when a test of the report hung in a join while a server served.
pub fn joined(changes: &[Change], report: &str, serving: bool) -> String {
    let lines: Vec<(&str, usize, &str)> = report.lines().filter_map(frame).collect();
    let waited = lines.windows(2).any(|p| {
        p[0].2 == "join" && p[0].0.ends_with("/threading.py") && p[1].0.contains("/tests/")
    });
    let mut out = String::new();
    if !(waited && serving) {
        return out;
    }
    for c in changes.iter().filter(|c| c.path.ends_with(".py") && !c.path.starts_with("tests/")) {
        let Some(after) = c.after.as_deref() else { continue };
        let text = String::from_utf8_lossy(after);
        for (code, n) in text.lines().map(str::trim).zip(1..) {
            let handed = code.split(['(', ',', ' ']).any(|w| w.ends_with(".join"));
            if !code.starts_with("return ") || !handed || code.contains(".join(") {
                continue;
            }
            out.push_str(&format!(
                "\nIn {}, line {n}, `{code}` hands the test the join of the thread as its \
                 stop. That thread runs serve_forever, which ends only once server.shutdown() \
                 is called, so the stop of the test waited forever. Return a stop that calls \
                 server.shutdown(), then server.server_close(), then joins the thread.\n",
                c.path
            ));
        }
    }
    out
}
