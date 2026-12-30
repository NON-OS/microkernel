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

//! Memory accounting state: the ring of recent events and the system total.
//! What each process mapped is kept on its block (process/core/pcb_mapped.rs).

use core::sync::atomic::{AtomicU64, AtomicUsize};
use spin::Mutex;

pub(super) const EVENT_CAP: usize = 20;
pub(super) const EVENT_ZERO: Event = Event { pid: 0, kind: 0, size: 0, va: 0, owner: 0, system: 0 };

#[derive(Clone, Copy)]
pub(super) struct Event {
    pub pid: u32,
    pub kind: u8,
    pub size: u64,
    pub va: u64,
    pub owner: u64,
    pub system: u64,
}

pub(super) static EVENTS: Mutex<[Event; EVENT_CAP]> = Mutex::new([EVENT_ZERO; EVENT_CAP]);
pub(super) static EVENT_CURSOR: AtomicUsize = AtomicUsize::new(0);
pub(super) static SYSTEM_BYTES: AtomicU64 = AtomicU64::new(0);

/// The block a mapping of `pid` is kept on: the leader of its thread group,
/// whose address space it is, or its own while the leader is gone.
pub(super) fn holder(
    pid: u32,
) -> Option<alloc::sync::Arc<crate::process::core::pcb::ProcessControlBlock>> {
    let pcb = crate::process::core::PROCESS_TABLE.find_by_pid(pid)?;
    let group = pcb.thread_group_id();
    if group == 0 || group == pid {
        return Some(pcb);
    }
    crate::process::core::PROCESS_TABLE.find_by_pid(group).or(Some(pcb))
}

/// Each process that holds mapped bytes, and how many.
pub(super) fn owners() -> alloc::vec::Vec<(u32, u64)> {
    let mut all = alloc::vec::Vec::new();
    crate::process::core::PROCESS_TABLE.each(|pcb| {
        let bytes = pcb.mapped.bytes();
        if bytes != 0 {
            all.push((pcb.pid, bytes));
        }
    });
    all
}
