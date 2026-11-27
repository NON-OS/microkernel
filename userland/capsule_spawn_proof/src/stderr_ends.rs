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

//! The other ends a child's stderr can have, read by the parent: nowhere,
//! with stdout still piped, and the message of a child that panics.

use std::process::{Command, Stdio};

use crate::parent::SELF;

/// stderr to nowhere, stdout piped: stdout alone arrives, and stderr's 256
/// KiB neither blocks the child nor leaks into stdout.
pub(super) fn null_stderr() -> Result<String, String> {
    use crate::split::{line, CODE, OUT_LINES};
    let out = Command::new(SELF)
        .arg("split")
        .stderr(Stdio::null())
        .output()
        .map_err(|e| format!("output: {e}"))?;
    let want_out: Vec<u8> = (0..OUT_LINES).flat_map(|i| line("O", i)).collect();
    match (out.status.code(), out.stdout == want_out, out.stderr.is_empty()) {
        (Some(CODE), true, true) => {
            Ok(format!("{} stdout bytes, stderr dropped", out.stdout.len()))
        }
        (code, same, empty) => {
            Err(format!("exit {code:?}, stdout as written {same}, stderr empty {empty}"))
        }
    }
}

/// A child that panics: the message is on its stderr, its stdout is empty,
/// and it did not exit cleanly.
pub(super) fn panic_on_stderr() -> Result<String, String> {
    use crate::split::PANIC_MARK;
    let out = Command::new(SELF).arg("split-panic").output().map_err(|e| format!("output: {e}"))?;
    let err = String::from_utf8_lossy(&out.stderr);
    match (out.status.success(), out.stdout.is_empty(), err.contains(PANIC_MARK)) {
        (false, true, true) => Ok(format!(
            "exit {:?}, {} bytes of panic message on stderr",
            out.status.code(),
            out.stderr.len()
        )),
        (ok, empty, found) => {
            Err(format!("success {ok}, stdout empty {empty}, marker on stderr {found}: {err:?}"))
        }
    }
}
