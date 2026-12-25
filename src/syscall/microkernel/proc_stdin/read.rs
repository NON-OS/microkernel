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

//! `MkStdinRead`: a child drains its own `stdin.<pid>` inbox.
//!
//! The inbox is a byte stream in the order it was fed: a read with a buffer
//! shorter than the next message takes what fits and leaves the rest first
//! in line, so nothing is dropped. The buffer is checked writable before
//! anything is taken; only one unmapped between that check and the copy
//! loses what was taken, and the read then says EFAULT. The kernel copy
//! is zeroed once handed on, since it can be what a person typed.
//!
//! A child started with its parent stdin (stdin route Parent,
//! process::stdio_route) reads where its parent reads, following each
//! the route of the parent; once a parent it reads through has gone, the stream
//! has ended.

use super::super::errnos::{ERRNO_FAULT, ERRNO_INVAL, ERRNO_NOENT, ERRNO_PERM};
use crate::process::current_process_id;
use crate::syscall::microkernel::stack_name::StackName;

pub fn sys_stdin_read(buf_ptr: u64, buf_len: usize) -> i64 {
    if buf_ptr == 0 || buf_len == 0 {
        return ERRNO_INVAL;
    }
    // The stdin of the process, whichever of its threads reads: a worker thread
    // asked an inbox of its own that never exists, and waited for ever.
    let caller = current_process_id().unwrap_or(0);
    if caller == 0 {
        return ERRNO_PERM;
    }
    let Some(source) = source_of(caller) else {
        return ERRNO_NOENT;
    };
    if crate::usercopy::validate_user_write(buf_ptr, buf_len).is_err() {
        return ERRNO_FAULT;
    }
    let name = StackName::of("stdin.", u64::from(source));
    let Some(mut bytes) = crate::ipc::nonos_inbox::take_front(name.as_str(), buf_len) else {
        /* A tool stdin its parent never fed ends after a bound, so the
         * tool exits and frees its slot (NKA-2026-139). */
        if crate::userspace::tool_capsules::stdin_ended(caller) {
            return ERRNO_NOENT;
        }
        return 0;
    };
    if bytes.is_empty() {
        return closed(name.as_str());
    }
    let copied = crate::usercopy::copy_to_user(buf_ptr, &bytes);
    let n = bytes.len() as i64;
    crate::crypto::secure_zero(&mut bytes);
    match copied {
        Ok(_) => n,
        Err(_) => ERRNO_FAULT,
    }
}

/*
 * The process whose `stdin.<pid>` inbox `pid` reads: itself, or up through
 * the parents an inherited stdin names. None once one of those has gone, or
 * past the hop bound, which sits above the deepest spawn tree.
 */
fn source_of(mut pid: u32) -> Option<u32> {
    use crate::process::stdio_route::{StdinRoute, MAX_HOPS};
    for _ in 0..MAX_HOPS {
        match crate::process::stdin_route(pid) {
            StdinRoute::Own => return Some(pid),
            StdinRoute::Parent => {
                pid = crate::process::get_parent_pid(pid)
                    .filter(|&p| super::super::process::sys_pid_alive(p) == 1)?;
            }
        }
    }
    None
}

/*
 * The parent closed this stdin with a zero-length MkProcInput. Put the marker
 * back so every later read also ends, as a closed file keeps answering end of
 * file, until the parent writes again behind it. Empty, it carries nothing to
 * scrub.
 */
fn closed(name: &str) -> i64 {
    if let Ok(marker) = crate::ipc::nonos_channel::IpcMessage::new(name, name, &[]) {
        let _ = crate::ipc::nonos_inbox::try_enqueue_strict(name, marker);
    }
    ERRNO_NOENT
}
