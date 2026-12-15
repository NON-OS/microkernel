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

//! A thread of the code that died while a test ran. A server thread that
//! raises ends with no answer sent, the test sees only a timeout or a
//! closed connection, and the traceback of the thread sits in a warning or
//! in the captured stderr, far from the failure the note reads (benchmark
//! project 47-calc-rpc, attempt three of a run: `conn.sendall(json.dumps(
//! response) + "\n")` raised TypeError in each request thread, and the
//! coder was told only "TimeoutError: timed out"). For each traceback of a
//! thread, the deepest frame in a written file is named with its line and
//! the error. An OSError in accept() is passed over: it is what a stop
//! that closes the listening socket wakes the accept loop with. The files
//! of the coder are read as text, never run.

use crate::tree::Change;

/// What opens the traceback of a thread, as Python prints it.
const THREAD: &str = "Exception in thread ";

/// The note for each thread of the code that died; nothing otherwise.
pub fn died(changes: &[Change], report: &str) -> String {
    let lines: Vec<&str> = report.lines().map(str::trim).collect();
    let mut out = String::new();
    for (k, _) in lines.iter().enumerate().filter(|(_, l)| l.contains(THREAD)) {
        let mut place = None;
        let mut error = None;
        for (j, line) in lines.iter().enumerate().skip(k + 1) {
            if let Some((path, n, func)) = frame(line) {
                let wrote = changes.iter().find(|c| path.ends_with(&format!("/{}", c.path)));
                if let Some(c) = wrote {
                    place = Some((c.path.as_str(), n, func, lines.get(j + 1).copied()));
                }
            } else if let Some(e) = raised(line) {
                error = Some(e);
                break;
            }
        }
        let (Some((path, n, func, code)), Some(error)) = (place, error) else { continue };
        let code = code.unwrap_or_default();
        if code.contains(".accept()") && error.starts_with("OSError") {
            continue;
        }
        let note = format!(
            "\nA thread of the code died while the test ran: in {path}, line {n}, in {func}, \
             `{code}` raised {error}. The thread ended there with nothing sent, so the test saw \
             only what came of that: fix this line.\n"
        );
        if !out.contains(&note) {
            out.push_str(&note);
        }
    }
    out
}

/// The path, line and function of a traceback frame:
/// `File "/tmp/wt/src/a.py", line 46, in handle`.
fn frame(line: &str) -> Option<(&str, &str, &str)> {
    let (path, rest) = line.strip_prefix("File \"")?.split_once("\", line ")?;
    let (n, func) = rest.split_once(", in ")?;
    Some((path, n, func))
}

/// The error that ends a traceback, as `TypeError: a bytes-like object`.
fn raised(line: &str) -> Option<&str> {
    let name = line.split(':').next()?;
    let dotted = name.chars().all(|c| c.is_alphanumeric() || c == '.' || c == '_');
    let error = name.ends_with("Error") || name.ends_with("Exception");
    (dotted && error).then_some(line)
}
