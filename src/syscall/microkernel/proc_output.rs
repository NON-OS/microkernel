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

//! Drain one stdout line a child capsule mirrored into its `stdout.<pid>`
//! inbox (see the MkDebug handler), with MkProcOutput, or one stderr line
//! from its `stderr.<pid>`, with MkProcError. A launcher polls this to show
//! a loaded capsule's output in its own window. Returns the number of bytes
//! copied, 0 when the inbox is empty, or a negative errno.
//!
//! A message longer than the caller's buffer is read in parts: the buffer
//! takes what fits and the rest stays first in line for the next call, so
//! no byte of a child's output is lost to a small buffer.
//!
//! A child that has exited keeps both inboxes until its parent has read
//! both dry: the first one found empty releases them only if the other is
//! empty too, or the child never had it.

use super::errnos::{ERRNO_FAULT, ERRNO_INVAL, ERRNO_PERM};
use crate::process::{current_process_id, get_parent_pid};

/// Which of a child's output inboxes a call drains.
#[derive(Clone, Copy)]
enum Stream {
    Stdout,
    Stderr,
}

impl Stream {
    fn name(self, pid: u32) -> alloc::string::String {
        match self {
            Stream::Stdout => crate::ipc::nonos_inbox::own_names::stdout(pid),
            Stream::Stderr => crate::ipc::nonos_inbox::own_names::stderr(pid),
        }
    }

    fn other(self) -> Stream {
        match self {
            Stream::Stdout => Stream::Stderr,
            Stream::Stderr => Stream::Stdout,
        }
    }
}

pub fn sys_proc_output(pid: u64, buf_ptr: u64, buf_len: usize) -> i64 {
    drain(Stream::Stdout, pid, buf_ptr, buf_len)
}

pub fn sys_proc_error(pid: u64, buf_ptr: u64, buf_len: usize) -> i64 {
    drain(Stream::Stderr, pid, buf_ptr, buf_len)
}

fn drain(stream: Stream, pid: u64, buf_ptr: u64, buf_len: usize) -> i64 {
    if buf_ptr == 0 || buf_len == 0 || pid == 0 || pid > u32::MAX as u64 {
        return ERRNO_INVAL;
    }
    // Only the parent that loaded the capsule may drain its output. Without
    // this any IPC-capable capsule could read another capsule's output by
    // passing its pid, since the inbox name is derived from the argument.
    let target = pid as u32;
    // The caller's process is the parent, whichever of its threads reads.
    let caller = current_process_id().unwrap_or(0);
    if crate::process::stdio_route::may_drain(caller, parent_of(target)).is_err() {
        return ERRNO_PERM;
    }
    // Checked before the line is taken, so a bad buffer loses nothing.
    if crate::usercopy::validate_user_write(buf_ptr, buf_len).is_err() {
        return ERRNO_FAULT;
    }
    let taken = crate::ipc::nonos_inbox::take_front(&stream.name(target), buf_len).filter(|b| !b.is_empty());
    let Some(mut bytes) = taken else {
        // A missing inbox reads as empty: a child without a stderr pipe.
        if crate::ipc::nonos_inbox::is_empty(&stream.other().name(target)) {
            crate::process::exit::postmortem::release(target);
        }
        return 0;
    };
    let copied = crate::usercopy::copy_to_user(buf_ptr, &bytes);
    let n = bytes.len() as i64;
    crate::crypto::secure_zero(&mut bytes);
    match copied {
        Ok(_) => n,
        Err(_) => ERRNO_FAULT,
    }
}

/// The pid that launched `pid`, from the PCB while it lives and from the
/// post-mortem stdout retention afterwards, so a parent can still drain a
/// short-lived child that has already been finalized.
fn parent_of(pid: u32) -> Option<u32> {
    get_parent_pid(pid).or_else(|| crate::process::exit::postmortem::retained_parent(pid))
}
