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

//! The process table as the kernel reports it: one header for the machine,
//! one entry per live process. Both mirror the kernel wire layout field
//! for field (src/syscall/microkernel/procstat_header.rs and
//! procstat_entry.rs); fields are appended, never inserted.

use core::mem::size_of;

use crate::syscall::{call_raw, N_MK_PROC_STAT};

/// Inline process name length; must match the PROC_NAME_LEN of the kernel.
pub const PROC_NAME_LEN: usize = 24;

/// The header layout this crate was built for.
pub const PROC_STAT_VERSION: u32 = 4;
/// `ProcStatEntry::flags` bit: Debug withheld by the spawn gate.
pub const PROC_FLAG_DEBUG_WITHHELD: u8 = 1;

/// state: 0 new, 1 ready, 2 running, 3 sleeping, 4 stopped, 5 zombie,
/// 6 terminated. priority: 0 idle, 1 low, 2 normal, 3 high, 4 realtime.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct ProcStatEntry {
    pub pid: u32,
    pub state: u8,
    pub name_len: u8,
    pub priority: u8,
    /// Bit 0, `PROC_FLAG_DEBUG_WITHHELD`: the spawn gate withheld the
    /// Debug its manifest offered, as it holds a secret or input.
    pub flags: u8,
    pub run_ticks: u64,
    pub caps: u64,
    pub mem_kb: u64,
    pub uptime_ms: u64,
    pub name: [u8; PROC_NAME_LEN],
    pub ppid: u32,
    pub _pad2: u32,
    pub syscalls: u64,
    pub ipc_tx: u64,
    pub ipc_rx: u64,
    pub faults: u64,
    pub switches: u64,
    pub user_ticks: u64,
    pub mapped_kb: u64,
    pub vma_count: u32,
    pub _pad3: u32,
}

impl ProcStatEntry {
    pub fn name_str(&self) -> &str {
        let n = (self.name_len as usize).min(PROC_NAME_LEN);
        core::str::from_utf8(&self.name[..n]).unwrap_or("")
    }
}

pub extern "C" fn mk_proc_stat(buf: *mut u8, max_entries: u32) -> i64 {
    // SAFETY: the pointers are those of the caller, passed on as given; this wrapper is
    // not yet unsafe (holes.md H-57). The kernel checks each against this
    // the mappings of the process: a wrong one fails or reaches only this process.
    unsafe { call_raw(N_MK_PROC_STAT, [buf as u64, max_entries as u64, 0, 0, 0, 0]) }
}

const _: () = assert!(size_of::<ProcStatEntry>() == crate::slice::bytes::PROC_STAT_ENTRY_LEN);
const _: () = assert!(
    size_of::<crate::ProcStatHeader>() == crate::slice::bytes::PROC_STAT_HEADER_LEN
);

// SAFETY: integer fields and a byte array only, padding spelled out: any bytes are a value.
unsafe impl crate::slice::out::Plain for ProcStatEntry {}
// SAFETY: integer fields and integer arrays only, padding-free: any bytes are a value.
unsafe impl crate::slice::out::Plain for crate::ProcStatHeader {}
