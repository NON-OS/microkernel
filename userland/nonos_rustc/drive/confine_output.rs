// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The arguments of a compile command that name a file rustc writes or a
//! tree it reads all of (confine.rs). cargo sets the output directory and
//! rustc-test the sysroot (compile.rs), so a command names neither.

/// Ok when `a`, `next` the argument after it, names no file outside the
/// build: `-o`, `--sysroot`, and an `--emit` or `--print` naming a path,
/// none of which cargo passes.
pub fn output(a: &str, next: &str) -> Result<(), &'static str> {
    if a.starts_with("-o") || a == "--sysroot" || a.starts_with("--sysroot=") {
        return Err("an output file or sysroot rustc-test did not set");
    }
    let value = match a {
        "--emit" | "--print" => Some(next),
        _ => a.strip_prefix("--emit=").or_else(|| a.strip_prefix("--print=")),
    };
    if value.is_some_and(|v| v.contains('=')) {
        return Err("an output named by path");
    }
    Ok(())
}
