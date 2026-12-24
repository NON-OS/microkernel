// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! `tool.linux`: the terminal's `linux` command runs the Linux personality
//! rather than an embedded tool.

extern crate alloc;

use crate::kernel_core::process_spawn::capsule_spawn::SpawnError;
#[cfg(feature = "nonos-capsule-linux")]
use crate::process::core::start_env::EnvRefused::TooBig;
use crate::syscall::microkernel::errnos::{ERRNO_ACCES, ERRNO_EXIST, ERRNO_INVAL, ERRNO_PERM};

/// The Linux personality, for the terminal's `linux` command. The program it
/// runs is read from the store and must carry its own proof, so naming one
/// grants nothing an unproven binary could use.
#[cfg(feature = "nonos-capsule-linux")]
pub(super) fn run(argv: &[u8]) -> Result<u32, i64> {
    /* Every argument as typed, an empty one included, as text or EINVAL. */
    let raw: alloc::vec::Vec<&[u8]> = argv.split(|&b| b == 0).collect();
    let argv = crate::process::core::argv_text::text_words(&raw).ok_or(ERRNO_INVAL)?;
    // Past the install bound it is E2BIG, as on every start route, not
    // EINVAL from set_argv: cargo retries with an @argfile only on E2BIG.
    if !crate::process::core::argv_bound::fits(&argv) {
        return Err(TooBig.errno());
    }
    crate::userspace::capsule_linux::spawn_terminal(argv).map_err(|e| {
        let line = alloc::format!("linux terminal spawn failed: {e:?}");
        crate::sys::boot_log::error(&line);
        spawn_errno(&e)
    })
}

/// A build without the personality has no `linux` to run.
#[cfg(not(feature = "nonos-capsule-linux"))]
pub(super) fn run(_argv: &[u8]) -> Result<u32, i64> {
    Err(crate::syscall::microkernel::errnos::ERRNO_NOENT)
}

/// The errno a refused spawn of a tool is reported by, as a capsule load
/// reports it: a live instance holding the endpoints of the role is EEXIST,
/// which the terminal says is one already running; a tool start whose
/// signed namespace names another tree is EPERM, as every refusal of a tool
/// start is (ADR 0006, the run page); arguments that open with a start
/// header, or an argv the install would still not hold, are EINVAL
/// (`tool_argv.rs`), though `run` answers E2BIG past the bound before any
/// spawn; any other refusal is EACCES.
pub(super) fn spawn_errno(e: &SpawnError) -> i64 {
    match e {
        SpawnError::EndpointCollision => ERRNO_EXIST,
        SpawnError::ToolNamespace => ERRNO_PERM,
        SpawnError::StartHeader | SpawnError::Argv => ERRNO_INVAL,
        _ => ERRNO_ACCES,
    }
}
