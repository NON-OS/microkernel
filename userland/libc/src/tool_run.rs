// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Run a baked, attested command-line tool by name. The tool is spawned
//! parented to the caller, so the caller drains its stdout with `mk_proc_output`
//! and feeds its stdin with `mk_proc_input`, and waits for exit with `mk_wait`.

use crate::syscall::{call_raw, N_MK_TOOL_RUN};

/// Run the baked tool named `name` (for example `b"tool.tokei"`) with `argv`, a
/// NUL-separated `name\0arg1\0...` blob (empty for none). Returns the new tool
/// pid, or a negative errno.
pub fn mk_tool_run(name: &[u8], argv: &[u8]) -> i64 {
    mk_tool_run_env(name, argv, &[])
}

/// `mk_tool_run` with `env`, the environment of the tool as `NAME=VALUE\0`
/// words (empty for none), which the kernel puts in its start header. A bad
/// name or a duplicate is EINVAL, past `ENV_VARS_MAX` or `ENV_BYTES_MAX` E2BIG.
#[must_use]
pub fn mk_tool_run_env(name: &[u8], argv: &[u8], env: &[u8]) -> i64 {
    let (at, len) = (env.as_ptr() as u64, env.len() as u64);
    // SAFETY: any pointer passed is from the borrowed slices of this function or
    // references, live and as long as the length beside it for the call.
    unsafe {
        call_raw(
            N_MK_TOOL_RUN,
            [
                name.as_ptr() as u64,
                name.len() as u64,
                argv.as_ptr() as u64,
                argv.len() as u64,
                at,
                len,
            ],
        )
    }
}
