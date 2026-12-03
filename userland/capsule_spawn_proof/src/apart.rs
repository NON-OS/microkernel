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

//! The parent's side of the split-streams check: a child's stdout and
//! stderr arrive apart through output(). stderr_ends.rs holds the other
//! ends a stderr can have; the child's side is split.rs.

use std::process::Command;

use crate::parent::SELF;

/// A child writes 256 KiB to stderr and a line to stdout after every 64 of
/// them; output() reads both. Each stream must come back whole, in order and
/// apart, and the child's exit code with them. stderr alone is four times
/// what its pipe holds, so a reader that took stdout to its end first would
/// wait forever on a child blocked on stderr.
pub(super) fn streams_apart() -> Result<String, String> {
    use crate::split::{line, CODE, ERR_LINES, OUT_LINES};
    let out = Command::new(SELF).arg("split").output().map_err(|e| format!("output: {e}"))?;
    let want_err: Vec<u8> = (0..ERR_LINES).flat_map(|i| line("E", i)).collect();
    let want_out: Vec<u8> = (0..OUT_LINES).flat_map(|i| line("O", i)).collect();
    if out.status.code() != Some(CODE) {
        return Err(format!("child exit {:?}, not {CODE}", out.status.code()));
    }
    if out.stdout != want_out {
        return Err(format!(
            "stdout: {} bytes, {} wanted, or not the stdout lines in order",
            out.stdout.len(),
            want_out.len()
        ));
    }
    if out.stderr != want_err {
        let at = out.stderr.iter().zip(&want_err).position(|(a, b)| a != b);
        return Err(format!(
            "stderr: {} bytes, {} wanted; first difference at {at:?}",
            out.stderr.len(),
            want_err.len()
        ));
    }
    Ok(format!(
        "{} stdout bytes and {} stderr bytes, each whole and apart",
        out.stdout.len(),
        out.stderr.len()
    ))
}
