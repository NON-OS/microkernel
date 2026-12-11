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

//! `MkStdoutWrite` and `MkStderrWrite` handlers. Program stdout: the bytes
//! go where the process stdout route says (process::stdio_route), into its
//! own `stdout.<pid>` inbox for its launcher or parent to drain, its parent
//! stdout, or nowhere. Program stderr goes by its stderr route: on along its
//! stdout route (the default, one stream), into its own `stderr.<pid>` inbox
//! for its parent, its parent stderr, or nowhere. A capsule holding `Capability::Debug`, in a build
//! with capsule serial output, also has what reaches its own inbox written
//! to the boot serial.
//!
//! A full inbox its parent reads (route Pipe) answers EAGAIN, and the writer
//! writes again; one whose parent has gone answers EPIPE. Every other full
//! inbox drops the write and reports it done: nothing drains most capsules.
//! The route walk and the enqueue are stdout_deliver.rs; the copy to serial
//! stays here, one of the two places the bytes of a process may reach it.
//!
//! The contract layer has already verified `Capability::IPC`; this layer
//! only validates the user buffer. Bounded to `MAX_LEN` bytes after which
//! the syscall returns `-EINVAL`. Empty calls are also rejected. Bytes
//! are passed through verbatim: this is the output of a program, not a
//! trust log, so it is never rewritten.

use super::errnos::{ERRNO_FAULT, ERRNO_INVAL};
use super::stdout_deliver::{deliver, deliver_err};

const MAX_LEN: usize = 256;

pub fn sys_stdout_write(user_ptr: u64, len: u64) -> i64 {
    with_user_bytes(user_ptr, len, |bytes| match crate::process::current_process_id() {
        Some(pid) => deliver(pid, bytes),
        None => bytes.len() as i64,
    })
}

pub fn sys_stderr_write(user_ptr: u64, len: u64) -> i64 {
    with_user_bytes(user_ptr, len, |bytes| match crate::process::current_process_id() {
        Some(pid) => deliver_err(pid, bytes),
        None => bytes.len() as i64,
    })
}

/// The bytes of the caller, checked and copied in, handed to `then`.
fn with_user_bytes(user_ptr: u64, len: u64, then: impl FnOnce(&[u8]) -> i64) -> i64 {
    if user_ptr == 0 || len == 0 {
        return ERRNO_INVAL;
    }
    let len = len as usize;
    if len > MAX_LEN {
        return ERRNO_INVAL;
    }
    match crate::usercopy::validate_user_read(user_ptr, len) {
        Ok(()) => {}
        Err(_) => return ERRNO_FAULT,
    }
    let mut buf = [0u8; MAX_LEN];
    if crate::usercopy::copy_from_user(user_ptr, &mut buf[..len]).is_err() {
        return ERRNO_FAULT;
    }
    then(&buf[..len])
}

/// As MkDebug: on serial only in a build with capsule serial output, and for
/// a process holding Debug whose stdout or stderr inbox this is.
pub(super) fn to_serial(pid: u32, bytes: &[u8]) {
    // The same test MkDebug makes, of the token of that process, validity
    // included, not those of the writer: an inherited stream is that of its parent.
    let debug =
        crate::process::with_process(pid, |p| p.capability_token().can_debug()).unwrap_or(false);
    if debug && cfg!(feature = "capsule-serial-debug") {
        crate::sys::serial::passthrough(bytes);
    }
}

/// Running, not a zombie: the test MkPidAlive makes.
pub(super) fn alive(pid: u32) -> bool {
    super::process::sys_pid_alive(pid) == 1
}
