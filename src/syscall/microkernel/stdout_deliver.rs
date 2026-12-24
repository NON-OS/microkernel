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

//! Where a stdout or stderr write goes: up the route chain to the inbox that
//! takes it, what a full inbox answers, and what a write the kernel heap
//! cannot hold answers: ENOMEM, counted and said (stdout_refused.rs).

use core::sync::atomic::{AtomicU64, Ordering};

use super::errnos::{ERRNO_AGAIN, ERRNO_NOMEM, ERRNO_PIPE};
use super::stdout_refused::{said_at, words, WORDS_MAX};
use super::stdout_write::{alive, to_serial};
use crate::process::stdio_route::{
    err_step, step, when_full, ErrStep, Full, Route, Step, MAX_HOPS,
};

/*
 * Follow the process of the writer, then each parent its route hands the write
 * on to, until an inbox takes it, a route discards it, or a parent the
 * stream needs has gone. MAX_HOPS sits above the deepest spawn tree, so it
 * ends a chain only if the parent links somehow loop.
 */
pub(super) fn deliver(pid: u32, bytes: &[u8]) -> i64 {
    deliver_from(pid, pid, bytes)
}

/// As `deliver`, for a write `writer` made, now at `pid` on its way.
fn deliver_from(writer: u32, mut pid: u32, bytes: &[u8]) -> i64 {
    let done = bytes.len() as i64;
    for _ in 0..MAX_HOPS {
        match step(crate::process::stdout_route(pid)) {
            Step::Discard => return done,
            Step::Inbox(route) => {
                let name = crate::ipc::nonos_inbox::own_names::stdout(pid);
                return into_inbox((writer, pid), route, &name, bytes);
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
pub(super) fn deliver_err(writer: u32, bytes: &[u8]) -> i64 {
    let (done, mut pid) = (bytes.len() as i64, writer);
    for _ in 0..MAX_HOPS {
        match err_step(crate::process::stderr_route(pid)) {
            ErrStep::AsStdout => return deliver_from(writer, pid, bytes),
            ErrStep::Discard => return done,
            ErrStep::Inbox => {
                let name = crate::ipc::nonos_inbox::own_names::stderr(pid);
                return into_inbox((writer, pid), Route::Pipe, &name, bytes);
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
 * Into `pid` inbox `name`, its `stdout.<pid>` or `stderr.<pid>`, for a write
 * `writer` made. The
 * enqueue decides, so a write racing another thread for the last slot is told to wait, not dropped. What
 * reaches serial is what the inbox took, or dropped by its route, so a write
 * told to wait is not doubled on serial when it comes again.
 */
fn into_inbox((writer, pid): (u32, u32), route: Route, name: &str, bytes: &[u8]) -> i64 {
    use crate::ipc::nonos_inbox::StrictEnqueueError;
    let done = bytes.len() as i64;
    let full = || match when_full(route, crate::process::get_parent_pid(pid).is_some_and(alive)) {
        Full::Wait => ERRNO_AGAIN,
        Full::Broken => ERRNO_PIPE,
        Full::Drop => done,
    };
    // Nothing drains most capsules: their full inbox is skipped without
    // building a message.
    if crate::ipc::nonos_inbox::is_full(name) {
        let rc = full();
        if rc == done {
            to_serial(writer, pid, bytes);
        }
        return rc;
    }
    let rc = match crate::ipc::nonos_channel::IpcMessage::new(name, name, bytes) {
        Ok(msg) => match crate::ipc::nonos_inbox::try_enqueue_strict(name, msg) {
            Err(StrictEnqueueError::QueueFull(_)) => full(),
            // Taken, or no inbox to take it (a capsule started without one).
            _ => done,
        },
        // A write is at most 256 bytes, far inside a message: a message
        // that cannot be built is one the heap could not spare.
        Err(_) => refused(),
    };
    if rc == done {
        to_serial(writer, pid, bytes);
    }
    rc
}

/// Writes refused since boot because the heap could not hold them.
static REFUSED: AtomicU64 = AtomicU64::new(0);

/*
 * A write the heap could not hold: nothing taken, ENOMEM so the writer
 * writes again, and the count said at the first and each power of ten,
 * in words built on the stack, as the heap is short.
 */
fn refused() -> i64 {
    let n = REFUSED.fetch_add(1, Ordering::Relaxed).wrapping_add(1);
    if said_at(n) {
        let mut out = [0u8; WORDS_MAX];
        let len = words(n, &mut out);
        if let Ok(text) = core::str::from_utf8(&out[..len]) {
            crate::log::log(crate::log::Severity::Warn, text);
        }
    }
    ERRNO_NOMEM
}
