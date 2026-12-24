// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The build script of run.links (ADR 0006, links tests, L4): rooted at
//! its unit directory, it makes OUT_DIR/l naming x and reads through it,
//! then leaves `ready` and waits, alive, until rustc-test has tried the
//! link and left `done`: a link goes with its maker, so the tool must try
//! it while the script lives.

use std::path::Path;
use std::time::Duration;

/// How long the script waits for the tool: past the wait of the tool, so
/// the tool, not the script, reports a step that never met.
const WAIT_MS: u64 = 150_000;
const POLL_MS: u64 = 50;

fn run(out: &Path) -> Result<(), String> {
    let at = |n: &str| out.join(n);
    std::fs::write(at("x"), "x\n").map_err(|e| format!("x: {e}"))?;
    std::os::unix::fs::symlink("x", at("l")).map_err(|e| format!("link l: {e}"))?;
    let read = std::fs::read_to_string(at("l")).map_err(|e| format!("read l: {e}"))?;
    if read != "x\n" {
        return Err("l does not read as x".into());
    }
    std::fs::write(at("ready"), "").map_err(|e| format!("ready: {e}"))?;
    for _ in 0..WAIT_MS / POLL_MS {
        if at("done").exists() {
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(POLL_MS));
    }
    Err("rustc-test never tried l".into())
}

fn main() -> Result<(), String> {
    let out = std::env::var_os("OUT_DIR").ok_or("no OUT_DIR")?;
    run(Path::new(&out))
}
