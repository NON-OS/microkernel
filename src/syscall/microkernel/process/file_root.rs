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

//! `MkFileRoot(pid, buf, len)`: the one tree a process may reach in the
//! store (security::local_build::rules). Returns 0 for a process the whole
//! store is open to, else the root's length, with the root written to `buf`.
//!
//! The file service asks it for each request's sender, just after it is
//! received, as it asks MkCapCheck. A rooted process never reads as unrooted:
//! a pid with no live process, an ended one included, is ESRCH and the
//! service refuses the request. A pid comes back to the table only after a
//! wrap of the 32-bit pid space, so the answer is the sender's.
//!
//! Only the process itself and the holder of the file service's endpoint may
//! ask: where a process is held is nobody else's to learn.

use crate::process::{current_process_id, get_process};
use crate::security::local_build::rules::may_read_root;
use crate::syscall::microkernel::errnos::{ERRNO_FAULT, ERRNO_PERM, ERRNO_RANGE, ERRNO_SRCH};

/// The service that enforces file roots.
const FILE_SERVICE: &str = "vfs_pool";

pub fn sys_file_root(pid: u64, buf: u64, len: u64) -> i64 {
    let Ok(pid) = u32::try_from(pid) else { return ERRNO_SRCH };
    let Some(caller) = current_process_id() else { return ERRNO_PERM };
    let Some(target) = get_process(pid).map(|p| group(pid, p.thread_group_id())) else {
        return ERRNO_SRCH;
    };
    let service = crate::services::registry::lookup_service(FILE_SERVICE)
        .and_then(|ep| get_process(ep.pid).map(|p| group(ep.pid, p.thread_group_id())));
    if !may_read_root(caller, target, service) {
        return ERRNO_PERM;
    }
    let Some(root) = crate::process::file_root(pid) else { return ERRNO_SRCH };
    let Some(root) = root else { return 0 };
    if (root.len() as u64) > len {
        return ERRNO_RANGE;
    }
    if crate::usercopy::copy_to_user(buf, root.as_bytes()).is_err() {
        return ERRNO_FAULT;
    }
    root.len() as i64
}

/// A thread's process: a group of 0 is its own.
fn group(pid: u32, tgid: u32) -> u32 {
    if tgid == 0 {
        pid
    } else {
        tgid
    }
}
