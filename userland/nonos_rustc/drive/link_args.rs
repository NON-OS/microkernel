// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The linker command rustc hands link.rs, checked and put as ld.lld
//! linked into rustc-test takes it.

use std::ffi::CString;
use std::io;
use std::os::unix::ffi::OsStrExt;
use std::process::Command;

/// The arguments of `cmd` as ld.lld takes them, argv[0] first, when it is a
/// command for rust-lld with no working directory of its own.
///
/// # Errors
///
/// `NotFound` for any other program, `InvalidInput` for a directory of its
/// own or an argument holding NUL.
pub fn lld_args(cmd: &Command) -> io::Result<Vec<CString>> {
    let program = cmd.get_program();
    let name = std::path::Path::new(program).file_name().map(OsStrExt::as_bytes);
    if name != Some(b"rust-lld".as_slice()) {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            format!("not rust-lld: {}", program.display()),
        ));
    }
    if let Some(dir) = cmd.get_current_dir() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("linker directory: {}", dir.display()),
        ));
    }
    let nul = |e| io::Error::new(io::ErrorKind::InvalidInput, e);
    let mut args = vec![CString::new("ld.lld").map_err(nul)?];
    for a in cmd.get_args() {
        args.push(CString::new(a.as_bytes()).map_err(nul)?);
    }
    Ok(args)
}

#[cfg(test)]
#[path = "link_args_tests.rs"]
mod tests;
