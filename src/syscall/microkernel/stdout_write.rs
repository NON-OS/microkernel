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
//! inbox drops the write and reports it done, as all of them did before:
//! nothing drains most capsules.
//!
//! The contract layer has already verified `Capability::IPC`; this layer
//! only validates the user buffer. Bounded to `MAX_LEN` bytes after which
//! the syscall returns `-EINVAL`. Empty calls are also rejected. Bytes
//! are passed through verbatim: this is the output of a program, not a
//! trust log, so it is never rewritten.

use super::errnos::{ERRNO_AGAIN, ERRNO_FAULT, ERRNO_INVAL, ERRNO_PIPE};
use crate::process::stdio_route::{err_step, step, when_full, ErrStep, Full, Route, Step, MAX_HOPS};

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

/*
 * Follow the process of the writer, then each parent its route hands the write
 * on to, until an inbox takes it, a route discards it, or a parent the
 * stream needs has gone. MAX_HOPS sits above the deepest spawn tree, so it
 * ends a chain only if the parent links somehow loop.
 */
fn deliver(mut pid: u32, bytes: &[u8]) -> i64 {
    let done = bytes.len() as i64;
    for _ in 0..MAX_HOPS {
        match step(crate::process::stdout_route(pid)) {
            Step::Discard => return done,
            Step::Inbox(route) => {
                return into_inbox(pid, route, &crate::ipc::nonos_inbox::own_names::stdout(pid), bytes)
            }
            Step::ToParent => match crate::process::get_parent_pid(pid).filter(|&p| alive(p)) {
                Some(parent) => pid = parent,
                None => return ERRNO_PIPE,
            },
        }
    }
    ERRNO_PIPE
}

/*
 * A stderr write climbs by stderr routes until one hands it to that
 * process stdout route, which goes on as a stdout write from there, or it
 * reaches a stderr pipe or a discard. The hops on both legs together stay
 * within MAX_HOPS twice over, each leg bounded on its own.
 */
fn deliver_err(mut pid: u32, bytes: &[u8]) -> i64 {
    let done = bytes.len() as i64;
    for _ in 0..MAX_HOPS {
        match err_step(crate::process::stderr_route(pid)) {
            ErrStep::AsStdout => return deliver(pid, bytes),
            ErrStep::Discard => return done,
            ErrStep::Inbox => {
                return into_inbox(pid, Route::Pipe, &crate::ipc::nonos_inbox::own_names::stderr(pid), bytes)
            }
            ErrStep::ToParent => match crate::process::get_parent_pid(pid).filter(|&p| alive(p)) {
                Some(parent) => pid = parent,
                None => return ERRNO_PIPE,
            },
        }
    }
    ERRNO_PIPE
}

/*
 * Into `pid` inbox `name`, its `stdout.<pid>` or `stderr.<pid>`. The enqueue decides, so a write
 * racing another thread for the last slot is told to wait, not dropped. What
 * reaches serial is what the inbox took, or dropped by its route, so a write
 * told to wait is not doubled on serial when it comes again.
 */
fn into_inbox(pid: u32, route: Route, name: &str, bytes: &[u8]) -> i64 {
    use crate::ipc::nonos_inbox::StrictEnqueueError;
    let done = bytes.len() as i64;
    let full = || match when_full(route, crate::process::get_parent_pid(pid).is_some_and(alive)) {
        Full::Wait => ERRNO_AGAIN,
        Full::Broken => ERRNO_PIPE,
        Full::Drop => done,
    };
    // Nothing drains most capsules: their full inbox is skipped without
    // building a message, as before.
    if crate::ipc::nonos_inbox::is_full(name) {
        let rc = full();
        if rc == done {
            to_serial(pid, bytes);
        }
        return rc;
    }
    let rc = match crate::ipc::nonos_channel::IpcMessage::new(name, name, bytes) {
        Ok(msg) => match crate::ipc::nonos_inbox::try_enqueue_strict(name, msg) {
            Err(StrictEnqueueError::QueueFull(_)) => full(),
            // Taken, or no inbox to take it (a capsule started without one).
            _ => done,
        },
        Err(_) => done,
    };
    if rc == done {
        to_serial(pid, bytes);
    }
    rc
}

/// As MkDebug: on serial only in a build with capsule serial output, and for
/// a process holding Debug whose stdout or stderr inbox this is.
fn to_serial(pid: u32, bytes: &[u8]) {
    // The same test MkDebug makes, of the token of that process, validity
    // included, not those of the writer: an inherited stream is that of its parent.
    let debug = crate::process::with_process(pid, |p| p.capability_token().can_debug()).unwrap_or(false);
    if debug && cfg!(feature = "capsule-serial-debug") {
        crate::sys::serial::passthrough(bytes);
    }
}

/// Running, not a zombie: the test MkPidAlive makes.
fn alive(pid: u32) -> bool {
    super::process::sys_pid_alive(pid) == 1
}
