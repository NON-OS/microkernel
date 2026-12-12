// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! A program a step starts: cargo, or one this run built. On NONOS std
//! starts it with MkProcSpawn, which needs ProcessSpawn of this program,
//! and for a program built here a tag of MkLocalSign too; a refusal is the
//! reason of the step, as std words it (adr/0006-clang-lld-image-bound-rustc.md).

use std::process::Command;

fn started(cmd: &mut Command) -> Result<std::process::Output, String> {
    let program = cmd.get_program().to_string_lossy().into_owned();
    cmd.output().map_err(|e| format!("{program} not started: {e}"))
}

/// The last lines of `bytes`, one line, for a reason.
fn tail(bytes: &[u8]) -> String {
    let text = String::from_utf8_lossy(bytes);
    let lines: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).collect();
    lines[lines.len().saturating_sub(3)..].join(" | ")
}

/// Ok when the program exits 0.
pub fn status(cmd: &mut Command) -> Result<String, String> {
    let out = started(cmd)?;
    if out.status.success() {
        return Ok(String::new());
    }
    Err(format!("{}: {}", out.status, tail(&out.stderr)))
}

/// Ok when the program exits 0 and writes `expected` to its stdout, byte
/// for byte.
pub fn expect(cmd: &mut Command, expected: &str) -> Result<String, String> {
    let out = started(cmd)?;
    let want = std::fs::read(expected).map_err(|e| format!("{expected}: {e}"))?;
    if !out.status.success() {
        return Err(format!("{}: {}", out.status, tail(&out.stderr)));
    }
    if out.stdout != want {
        return Err(format!("stdout is not {expected}: {}", tail(&out.stdout)));
    }
    Ok(String::new())
}
