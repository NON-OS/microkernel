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

//! `MkStdoutWrite` handler. Program stdout: the bytes go where the
//! process's stdout route says (process::stdio_route), into its own
//! `stdout.<pid>` inbox for its launcher or parent to drain, its parent's
//! stdout, or nowhere. A capsule holding `Capability::Debug`, in a build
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
//! are passed through verbatim: this is a program's own output, not a
//! trust log, so it is never rewritten.

use super::errnos::{ERRNO_AGAIN, ERRNO_FAULT, ERRNO_INVAL, ERRNO_PIPE};
use crate::process::stdio_route::{step, when_full, Full, Route, Step, MAX_HOPS};

const MAX_LEN: usize = 256;

pub fn sys_stdout_write(user_ptr: u64, len: u64) -> i64 {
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
    deliver(&buf[..len])
}

/*
 * Follow the writer's process, then each parent its route hands the write
 * on to, until an inbox takes it, a route discards it, or a parent the
 * stream needs has gone. MAX_HOPS sits above the deepest spawn tree, so it
 * ends a chain only if the parent links somehow loop.
 */
fn deliver(bytes: &[u8]) -> i64 {
    let done = bytes.len() as i64;
    let Some(mut pid) = crate::process::current_process_id() else {
        return done;
    };
    for _ in 0..MAX_HOPS {
        match step(crate::process::stdout_route(pid)) {
            Step::Discard => return done,
            Step::Inbox(route) => return into_inbox(pid, route, bytes),
            Step::ToParent => match crate::process::get_parent_pid(pid).filter(|&p| alive(p)) {
                Some(parent) => pid = parent,
                None => return ERRNO_PIPE,
            },
        }
    }
    ERRNO_PIPE
}

/*
 * Into `pid`'s own `stdout.<pid>` inbox. The enqueue decides, so a write
 * racing another thread for the last slot is told to wait, not dropped. What
 * reaches serial is what the inbox took, or dropped by its route, so a write
 * told to wait is not doubled on serial when it comes again.
 */
fn into_inbox(pid: u32, route: Route, bytes: &[u8]) -> i64 {
    use crate::ipc::nonos_inbox::StrictEnqueueError;
    let done = bytes.len() as i64;
    let name = crate::ipc::nonos_inbox::own_names::stdout(pid);
    let full = || match when_full(route, crate::process::get_parent_pid(pid).is_some_and(alive)) {
        Full::Wait => ERRNO_AGAIN,
        Full::Broken => ERRNO_PIPE,
        Full::Drop => done,
    };
    // Nothing drains most capsules: their full inbox is skipped without
    // building a message, as before.
    if crate::ipc::nonos_inbox::is_full(&name) {
        let rc = full();
        if rc == done {
            to_serial(pid, bytes);
        }
        return rc;
    }
    let rc = match crate::ipc::nonos_channel::IpcMessage::new(&name, &name, bytes) {
        Ok(msg) => match crate::ipc::nonos_inbox::try_enqueue_strict(&name, msg) {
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
/// a process holding Debug whose stdout this is.
fn to_serial(pid: u32, bytes: &[u8]) {
    // The same test MkDebug makes, of that process's own token, validity
    // included, not the writer's: an inherited stream is its parent's.
    let debug = crate::process::with_process(pid, |p| p.capability_token().can_debug()).unwrap_or(false);
    if debug && cfg!(feature = "capsule-serial-debug") {
        crate::sys::serial::passthrough(bytes);
    }
}

/// Running, not a zombie: the test MkPidAlive makes.
fn alive(pid: u32) -> bool {
    super::process::sys_pid_alive(pid) == 1
}
