// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! This program as cargo names it, RUSTC and CARGO. Where the C library
//! has no `/proc/self/exe` to read, as on NONOS, std finds no `current_exe`,
//! and the program is the image of a bare argv[0], as nonos-std names it.

use std::io;
use std::path::PathBuf;

/// This program from `exe`, `std::env::current_exe`, else from `argv0`,
/// a bare name, as `/capsules/NAME.elf`.
///
/// # Errors
///
/// When neither names it: the error of `exe`.
pub fn this(exe: io::Result<PathBuf>, argv0: Option<&str>) -> Result<PathBuf, String> {
    exe.or_else(|e| match argv0 {
        Some(name) if !matches!(name, "" | "." | "..") && !name.contains('/') => {
            Ok(PathBuf::from(format!("/capsules/{name}.elf")))
        }
        _ => Err(format!("this program is not found: {e}")),
    })
}

#[cfg(test)]
#[path = "program_tests.rs"]
mod tests;
