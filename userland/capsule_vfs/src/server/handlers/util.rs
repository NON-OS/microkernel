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

use crate::blk::error::BlkError;
use crate::protocol::EPERM;
use crate::protocol::{EACCES, EBADF, EEXIST, EINVAL, EISDIR, ENOENT, ENOSPC, ENOTDIR, ENOTEMPTY};
use crate::protocol::{EAGAIN, EIO, EMFILE, ENAMETOOLONG, ENFILE, ENODEV, EROFS, EUCLEAN};
use crate::store::StoreError;

// A name already in the TOC and the extent budget (MAX_TOTAL_BYTES) are both
// refusals a caller can act on, so they must not collapse into the generic
// EINVAL a malformed request gets. Nor may the three failure of the store
// families: no NONOS disk (a live boot, by design), a disk that faulted, and
// a store that does not decode used to share that EINVAL, so a caller could
// not tell "nothing to keep it on" from "what you keep it on is damaged".
pub(super) fn map_blk_err(e: BlkError) -> i32 {
    match e {
        BlkError::Exists => EEXIST,
        BlkError::BadLength | BlkError::NoSpace => ENOSPC,
        BlkError::NoService => ENODEV,
        BlkError::Transport(_) | BlkError::Status(_) => EIO,
        BlkError::ShortReply(_) | BlkError::BadContainer => EUCLEAN,
        BlkError::Inval | BlkError::NoMemory => EINVAL,
        BlkError::Refused => EACCES,
    }
}

pub(super) fn map_store_err(e: StoreError) -> i32 {
    match e {
        StoreError::NotFound => ENOENT,
        StoreError::BadFd => EBADF,
        StoreError::Full => ENOSPC,
        StoreError::AccessDenied => EACCES,
        StoreError::Exists => EEXIST,
        StoreError::NotEmpty => ENOTEMPTY,
        StoreError::IsDir => EISDIR,
        StoreError::NotDir => ENOTDIR,
        StoreError::Inval => EINVAL,
        StoreError::WouldBlock => EAGAIN,
        StoreError::Io => EIO,
        StoreError::NameTooLong => ENAMETOOLONG,
        StoreError::ReadOnly => EROFS,
        StoreError::OwnerHandles => EMFILE,
        StoreError::AllHandles => ENFILE,
        StoreError::NotPermitted => EPERM,
    }
}

fn resolve_caller(payload_pid: u32, sender_pid: u32) -> Option<u32> {
    if sender_pid == 0 {
        return Some(payload_pid);
    }
    if payload_pid == sender_pid {
        return Some(sender_pid);
    }
    None
}

// Caller pid is the first 4 bytes of every payload. For a CPL=3 sender
// (`sender_pid != 0`) the payload pid must match the kernel-attested
// sender pid; the kernel-side mirror (`sender_pid == 0`) is the TCB and
// keeps the payload pid. Returns `(owner, rest)`, EINVAL on a too-short
// payload, or EACCES on an impersonation attempt.
//
// The owner is the process of the attested pid, not the thread. A thread is a
// pid of its own, and handles were keyed by it, so a file opened on one
// thread of a program was a bad handle on every other: a writer thread, a
// thread pool, the jobs of the cargo. Handles, file ownership and quotas belong to
// the process; a handle is closed when the process ends (reap.rs), not
// when the thread that opened it does.
pub(crate) fn split_caller(payload: &[u8], sender_pid: u32) -> Result<(u32, &[u8]), i32> {
    if payload.len() < 4 {
        return Err(EINVAL);
    }
    let payload_pid = u32::from_le_bytes([payload[0], payload[1], payload[2], payload[3]]);
    match resolve_caller(payload_pid, sender_pid) {
        Some(pid) => Ok((process_of(pid), &payload[4..])),
        None => Err(EACCES),
    }
}

// The process `pid` runs in. Owner 0, the kernel speaking for itself, stays
// 0. A pid the kernel no longer names (its sender ended after sending) keeps
// its own pid: nothing it opens outlives the next reap.
fn process_of(pid: u32) -> u32 {
    if pid == 0 {
        return 0;
    }
    let g = nonos_libc::mk_thread_group(pid);
    match u32::try_from(g) {
        Ok(g) if g != 0 => g,
        _ => pid,
    }
}
