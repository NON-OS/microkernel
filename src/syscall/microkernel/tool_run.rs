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

//! `sys_tool_run`: starts one baked, attested command-line tool by service
//! name with a NUL-separated argv, parented to the caller; `tool.linux` and
//! `tool.qwen` run the Linux personality instead.

use super::errnos::{ERRNO_FAULT, ERRNO_INVAL, ERRNO_PERM};
use crate::process::core::start_env::{EnvRefused, StartEnv, ENV_BYTES_MAX};
use crate::security::local_build::start_check::check;
use crate::security::local_build::start_rule::Form;
use crate::usercopy::{read_user_bytes, validate_user_read};

const MAX_NAME: usize = 48;
const MAX_ARGV: usize = 4096;

/// `MkToolRun(name_ptr, name_len, argv_ptr, argv_len, env_ptr, env_len)`. Run one of the baked,
/// attested command-line tools by its service name (for example `tool.tokei`),
/// parented to the caller so the caller feeds its stdin and drains its stdout
/// through the existing `MkProcInput`/`MkProcOutput` path. `argv` is the tool
/// NUL-separated argument blob (`name\0arg1\0...`), empty for none. Returns the
/// new tool pid, or an errno. Only the baked set can be named, so a caller can
/// never point this at an arbitrary binary. `tool.linux` and `tool.qwen` are
/// the exceptions that are not embedded tools. `tool.linux` is the Linux
/// personality for the terminal `linux` command, `argv` the command as typed.
/// For `tool.qwen`, `argv` is a tier word from the allowlist in
/// `capsule_linux/terminal/tier.rs` (empty for `small`) and the child is the Linux
/// personality running that tier on the terminal of the caller. Any other word
/// is EINVAL, all terminal-run slots held is EBUSY. `window\0<tier>` checks
/// the tier word against the same allowlist and queues that tier in its own
/// desktop window, returning 0 (init starts it, so there is no pid yet).
/// `env` is the environment of the tool as `NAME=VALUE\0` words, 0/0 for
/// none; the kernel puts it in the start header (`process/core/start_header.rs`).
#[must_use]
pub fn sys_tool_run(
    name_ptr: u64,
    name_len: u64,
    argv_ptr: u64,
    argv_len: u64,
    env_ptr: u64,
    env_len: u64,
) -> i64 {
    // A local build starts nothing: no ProcessSpawn, and no tool either. Nor
    // does a rooted process, by the start rule asked of the process of the
    // caller (start_check.rs).
    if crate::process::current_is_local_build() {
        return ERRNO_PERM;
    }
    if check(Form::ToolRun, crate::process::current_process_id()).is_err() {
        return ERRNO_PERM;
    }
    let nlen = name_len as usize;
    if nlen == 0 || nlen > MAX_NAME || validate_user_read(name_ptr, nlen).is_err() {
        return ERRNO_INVAL;
    }
    let name = match read_user_bytes(name_ptr, nlen) {
        Ok(b) => b,
        Err(_) => return ERRNO_FAULT,
    };
    let alen = argv_len as usize;
    if alen > MAX_ARGV {
        return ERRNO_INVAL;
    }
    let argv = if alen == 0 {
        alloc::vec::Vec::new()
    } else {
        if validate_user_read(argv_ptr, alen).is_err() {
            return ERRNO_INVAL;
        }
        match read_user_bytes(argv_ptr, alen) {
            Ok(b) => b,
            Err(_) => return ERRNO_FAULT,
        }
    };
    let env = match start_env(env_ptr, env_len) {
        Ok(env) => env,
        Err(errno) => return errno,
    };
    if !env.fits_beside(alen) {
        return EnvRefused::TooBig.errno();
    }
    match crate::userspace::tool_capsules::run_named(&name, &argv, env) {
        Ok(pid) => pid as i64,
        Err(errno) => errno,
    }
}

// One copy, parsed as copied: what the tool is given is what was checked.
fn start_env(env_ptr: u64, env_len: u64) -> Result<StartEnv, i64> {
    let len = usize::try_from(env_len).map_err(|_| EnvRefused::TooBig.errno())?;
    if len == 0 {
        return Ok(StartEnv::default());
    }
    if len > ENV_BYTES_MAX {
        return Err(EnvRefused::TooBig.errno());
    }
    if validate_user_read(env_ptr, len).is_err() {
        return Err(ERRNO_INVAL);
    }
    let blob = read_user_bytes(env_ptr, len).map_err(|_| ERRNO_FAULT)?;
    StartEnv::parse(&blob).map_err(EnvRefused::errno)
}
