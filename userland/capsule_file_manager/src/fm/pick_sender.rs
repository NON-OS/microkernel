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

//! Who sent a pick frame, from the kernel and the window manager alone: the
//! sender's thread group, whether the window in front is that process's,
//! and the name the kernel holds for it. Nothing here is read from the
//! frame, so a program cannot name itself as another.

extern crate alloc;

use alloc::string::String;
use alloc::vec;

use nonos_libc::slice::bytes::proc_stat_into;
use nonos_libc::slice::service::service_lookup_into;
use nonos_libc::{ipc_call, mk_thread_group, ProcStatEntry, ProcStatHeader};

const WM_MAGIC: u32 = 0x4E57_4D50;
const OP_QUERY_FOCUS: u16 = 0x000D;
const HDR_LEN: usize = 20;
const FOCUS_WAIT_MS: u64 = 150;
const MAX_PROCS: usize = 256;

/// The sender as the kernel and the window manager say it.
pub struct Facts {
    pub group: u32,
    pub in_front: bool,
    pub name: String,
}

/// The thread group of `pid`; 0 for a pid the kernel no longer names.
pub fn group_of(pid: u32) -> u32 {
    if pid == 0 {
        return 0;
    }
    u32::try_from(mk_thread_group(pid)).unwrap_or(0)
}

/// The pid that owns the focused window, as the window manager answers.
fn focused_owner() -> Option<u32> {
    let (mut port, mut pid) = (0u32, 0u32);
    if service_lookup_into(b"wm", Some(&mut port), Some(&mut pid)) < 0 || port == 0 {
        return None;
    }
    let mut tx = [0u8; HDR_LEN];
    tx[0..4].copy_from_slice(&WM_MAGIC.to_le_bytes());
    tx[4..6].copy_from_slice(&1u16.to_le_bytes());
    tx[6..8].copy_from_slice(&OP_QUERY_FOCUS.to_le_bytes());
    let mut rx = [0u8; HDR_LEN + 4 + 8];
    let rc = ipc_call(u64::from(port), &tx, &mut rx[..], FOCUS_WAIT_MS);
    if rc < rx.len() as i64
        || rx[0..4] != WM_MAGIC.to_le_bytes()
        || rx[HDR_LEN..HDR_LEN + 4] != [0; 4]
    {
        return None;
    }
    let owner = u32::from_le_bytes([rx[24], rx[25], rx[26], rx[27]]);
    (owner != 0).then_some(owner)
}

/// The name the kernel's process table holds for `group`.
fn name_of(group: u32) -> String {
    let (head, row) =
        (core::mem::size_of::<ProcStatHeader>(), core::mem::size_of::<ProcStatEntry>());
    let mut buf = vec![0u8; head + MAX_PROCS * row];
    let Ok(count) = usize::try_from(proc_stat_into(&mut buf[..])) else { return String::new() };
    for i in 0..count.min(MAX_PROCS) {
        let Some(bytes) = buf.get(head + i * row..head + (i + 1) * row) else { break };
        // SAFETY: `bytes` is size_of::<ProcStatEntry>() bytes of `buf`, so the
        // read is in bounds; read_unaligned needs no alignment, and the entry
        // is repr(C) with integer and byte-array fields only, so any bytes are
        // a valid value.
        let e: ProcStatEntry =
            unsafe { core::ptr::read_unaligned(bytes.as_ptr() as *const ProcStatEntry) };
        if e.pid == group {
            return String::from(e.name_str());
        }
    }
    String::new()
}

/// The facts of `pid`; the name only when `asking`, as only an ask needs it.
pub fn facts(pid: u32, asking: bool) -> Facts {
    let group = group_of(pid);
    let in_front = asking && group != 0 && focused_owner().map(group_of) == Some(group);
    let name = if in_front { name_of(group) } else { String::new() };
    Facts { group, in_front, name }
}
