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

//! The facts of the kernel for the focus rule (focus/grant.rs): a process thread
//! group, and its row in the process table (who started it, when, its name).

use alloc::vec;

use nonos_libc::{mk_proc_stat, mk_syscall_raw, ProcStatEntry, ProcStatHeader};

use crate::focus::{may_take, Asker, Holder};
use crate::state::Context;

use super::shell_pid::shell_pid;

/// MkThreadGroup: a thread process, or the pid of a process.
const THREAD_GROUP: i64 = u32::from_le_bytes(*b"MTGR") as i64;
/// The most processes one read of the table returns.
const MAX_PROCS: usize = 256;
const HEADER_LEN: usize = core::mem::size_of::<ProcStatHeader>();
const ENTRY_LEN: usize = core::mem::size_of::<ProcStatEntry>();

/// The process `pid` runs in; None for 0 or a pid the kernel no longer names.
pub(crate) fn group_of(pid: u32) -> Option<u32> {
    if pid == 0 {
        return None;
    }
    let g = mk_syscall_raw(THREAD_GROUP, [u64::from(pid), 0, 0, 0, 0, 0]);
    u32::try_from(g).ok().filter(|g| *g != 0)
}

/// `pid` as the focus rule sees it: its group, its process table row, and
/// when the table was read, on the clock its start time is on. A pid of 0
/// gives the time of only the reading.
pub(crate) fn asker(pid: u32) -> Asker {
    let mut a = Asker { group: group_of(pid), ..Asker::default() };
    let mut buf = vec![0u8; HEADER_LEN + MAX_PROCS * ENTRY_LEN];
    let written = mk_proc_stat(buf.as_mut_ptr(), MAX_PROCS as u32);
    let Ok(count) = usize::try_from(written) else { return a };
    // SAFETY: `buf` is a zero-filled Vec longer than HEADER_LEN =
    // size_of::<ProcStatHeader>(), so the read is in bounds; read_unaligned
    // needs no alignment, and the header is repr(C) with integer fields only,
    // so any bytes are a valid value.
    let header: ProcStatHeader =
        unsafe { core::ptr::read_unaligned(buf.as_ptr() as *const ProcStatHeader) };
    a.now_ms = Some(header.uptime_ms);
    let Some(group) = a.group else { return a };
    for i in 0..count.min(MAX_PROCS) {
        let off = HEADER_LEN + i * ENTRY_LEN;
        let Some(bytes) = buf.get(off..off + ENTRY_LEN) else { break };
        // SAFETY: `bytes` is ENTRY_LEN = size_of::<ProcStatEntry>() bytes of
        // `buf`, so the read is in bounds; read_unaligned needs no alignment,
        // and the entry is repr(C) with integer and byte-array fields only, so
        // any bytes are a valid value.
        let e: ProcStatEntry =
            unsafe { core::ptr::read_unaligned(bytes.as_ptr() as *const ProcStatEntry) };
        if e.pid != group {
            continue;
        }
        a.started_ms = header.uptime_ms.checked_sub(e.uptime_ms);
        a.parent_group = group_of(e.ppid);
        let n = usize::from(e.name_len).min(a.name.len()).min(e.name.len());
        a.name[..n].copy_from_slice(&e.name[..n]);
        a.name_len = n as u8;
        break;
    }
    a
}

/// Who holds focus now, by thread group, as the rule takes it.
fn holder(ctx: &Context) -> Holder {
    match (ctx.focus.current(), ctx.focus.last()) {
        (Some(f), _) => group_of(f.owner_pid).map_or(Holder::Was(None), Holder::Is),
        (None, Some(last)) => Holder::Was(group_of(last.owner_pid)),
        (None, None) => Holder::Never,
    }
}

/// Whether `sender_pid` may take focus now without a press; a grant it
/// matches is used up.
pub(crate) fn may_focus(ctx: &mut Context, sender_pid: u32) -> bool {
    let holder = holder(ctx);
    let shell = group_of(shell_pid());
    let me = asker(sender_pid);
    may_take(holder, shell, &me, &mut ctx.grants)
}
