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

//! A run whose every test passed and that still did not end. Python waits
//! for each thread that is no daemon before it exits, so a server loop
//! left blocked in accept() after its stop holds the run until it runs out
//! of time, and the report shows the tests passed and nothing else to fix
//! (benchmark project 44-line-server, attempt six of a run: all five tests
//! passed, `stop` only set an event, and the accept loop ran on in a thread
//! started with no daemon). The threads the written files start with no
//! daemon are named. The files of the coder are read as text, never run.

use crate::check::TIMED_OUT;
use crate::tree::Change;

/// The note for a run that passed every test and timed out; nothing when a
/// test failed or the run ended.
pub fn lingered(changes: &[Change], report: &str) -> String {
    let passed = report.lines().any(|l| {
        let words: Vec<&str> = l.trim_matches(['=', ' ']).split_whitespace().collect();
        let n = |w: &str| w.parse::<u32>().is_ok();
        matches!(words.as_slice(), [k, "passed"] | [k, "passed", "in", _] if n(k))
    });
    if !passed || !report.contains(TIMED_OUT) {
        return String::new();
    }
    let mut out = String::from(
        "\nEvery test passed, and the run still did not end: Python waits for each thread that \
         is no daemon before it exits, and a thread the code started still runs, as a loop \
         blocked in accept() does after its stop. Start each such thread with daemon=True, and \
         make stop end its loop: call shutdown(socket.SHUT_RDWR) and close() on the listening \
         socket, so accept() returns.\n",
    );
    for c in changes.iter().filter(|c| c.path.ends_with(".py")) {
        let Some(text) = c.after.as_deref().map(String::from_utf8_lossy) else { continue };
        for (code, n) in text.lines().map(str::trim).zip(1..) {
            if !code.contains("Thread(") || code.contains("daemon=True") || code.starts_with('#') {
                continue;
            }
            let var = code.split_once(" = ").map(|(v, _)| v.trim()).unwrap_or_default();
            if !var.is_empty() && text.contains(&format!("{var}.daemon = True")) {
                continue;
            }
            out.push_str(&format!("In {}, line {n}, `{code}` starts no daemon.\n", c.path));
        }
    }
    out
}
