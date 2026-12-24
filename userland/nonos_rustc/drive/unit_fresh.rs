// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The unit directory of a build script as cargo leaves it just before the
//! start (ADR 0006, side child page): `out`, empty, and at most
//! `invoked.timestamp` holding the one line cargo writes there. Anything
//! more, a compiled script among it, is a directory that roots no script.

use std::fs;
use std::io;
use std::path::Path;

fn err(path: &Path, e: io::Error) -> String {
    format!("{}: {e}", path.display())
}

/// What `set_invocation_time` of cargo-util writes, the file read for its
/// mtime alone.
pub const STAMP: &[u8] = b"This file has an mtime of when this was started.";

/// `u` holds `out`, an empty directory, and besides it at most
/// `invoked.timestamp` holding `STAMP`, as cargo leaves a fresh unit.
pub fn fresh(u: &Path) -> Result<(), String> {
    let other = |what: &str| format!("{}: {what} in a unit directory (EPERM)", u.display());
    for e in fs::read_dir(u).map_err(|e| err(u, e))? {
        let e = e.map_err(|e| err(u, e))?;
        let meta = e.metadata().map_err(|x| err(&e.path(), x))?;
        let empty = match e.file_name().to_str() {
            Some("out") if meta.is_dir() => {
                fs::read_dir(e.path()).map_err(|x| err(&e.path(), x))?.next().is_none()
            }
            Some("invoked.timestamp")
                if meta.is_file() && u64::try_from(STAMP.len()) == Ok(meta.len()) =>
            {
                fs::read(e.path()).map_err(|x| err(&e.path(), x))? == STAMP
            }
            _ => false,
        };
        if !empty {
            return Err(other(&format!("{} not left by cargo", e.file_name().to_string_lossy())));
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "unit_fresh_tests.rs"]
mod tests;
