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

//! `MkThreadName(op, pid, ptr, len)`: the label of a thread (process/core
//! thread_label.rs). Op 0 sets the caller from the name at `ptr`, and
//! names no other thread; op 1 copies `pid` into `ptr` and answers its
//! length, for a caller that may read it.

use crate::process::core::thread_label::{label_of, may_read, LABEL_LEN};
use crate::syscall::microkernel::errnos::{ERRNO_FAULT, ERRNO_INVAL, ERRNO_PERM, ERRNO_SRCH};

/// Set the label of the caller.
const OP_SET: u64 = 0;
/// Read the label of a thread.
const OP_GET: u64 = 1;

/// The most of a name read: a label bytes and the rest of a character
/// that starts inside them.
const NAME_READ: usize = LABEL_LEN + 3;

pub fn sys_thread_name(op: u64, pid: u64, ptr: u64, len: u64) -> i64 {
    match op {
        OP_SET => set(pid, ptr, len),
        OP_GET => get(pid, ptr, len),
        _ => ERRNO_INVAL,
    }
}

fn set(pid: u64, ptr: u64, len: u64) -> i64 {
    let Some(me) = crate::process::current_pid() else { return ERRNO_PERM };
    // A thread names itself: 0 or its own pid, never another.
    if pid != 0 && pid != u64::from(me) {
        return ERRNO_PERM;
    }
    let mut name = [0u8; NAME_READ];
    let take = usize::try_from(len).map_or(NAME_READ, |n| n.min(NAME_READ));
    if crate::usercopy::copy_from_user(ptr, &mut name[..take]).is_err() {
        return ERRNO_FAULT;
    }
    let Ok(label) = label_of(&name[..take]) else { return ERRNO_INVAL };
    let Some(pcb) = crate::process::get_process_table().find_by_pid(me) else {
        return ERRNO_SRCH;
    };
    *pcb.label.lock() = label;
    0
}

fn get(pid: u64, ptr: u64, len: u64) -> i64 {
    let Ok(pid) = u32::try_from(pid) else { return ERRNO_INVAL };
    let Some(me) = crate::process::current_pid() else { return ERRNO_PERM };
    let table = crate::process::get_process_table();
    let Some(them) = table.find_by_pid(pid) else { return ERRNO_SRCH };
    let Some(caller) = table.find_by_pid(me) else { return ERRNO_SRCH };
    let group = |p: &crate::process::ProcessControlBlock| {
        p.tgid.load(core::sync::atomic::Ordering::Relaxed)
    };
    let hosts = crate::process::foreign::supervisor_of(pid) == Some(me);
    let all = super::super::procstat_redact::sees_all();
    // One not to be read is answered as one that is not there.
    if !may_read(group(&them) == group(&caller), hosts, all) {
        return ERRNO_SRCH;
    }
    let label = *them.label.lock();
    let bytes = label.as_bytes();
    if usize::try_from(len).map_or(false, |n| n < bytes.len()) {
        return ERRNO_INVAL;
    }
    if crate::usercopy::copy_to_user(ptr, bytes).is_err() {
        return ERRNO_FAULT;
    }
    bytes.len() as i64
}
