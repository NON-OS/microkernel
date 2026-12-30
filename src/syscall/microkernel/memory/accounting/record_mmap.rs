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

//! Recording an mmap: the mapped bytes of the system, the mapping process
//! total, and an event in the ring.

use core::sync::atomic::Ordering;

use super::state::{Event, EVENTS, EVENT_CAP, EVENT_CURSOR, SYSTEM_BYTES};

pub(crate) fn record_mmap(pid: u32, size: usize, va: u64) {
    let size = size as u64;
    let old = SYSTEM_BYTES
        .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |v| Some(v.saturating_add(size)))
        .unwrap_or_else(|v| v);
    let system = old.saturating_add(size);
    // Charged to the block of the process, which every process has.
    let total = match crate::process::core::PROCESS_TABLE.find_by_pid(pid) {
        Some(pcb) => pcb.mapped.mapped(size),
        None => size,
    };
    let idx = EVENT_CURSOR.fetch_add(1, Ordering::Relaxed) % EVENT_CAP;
    EVENTS.lock()[idx] = Event { pid, kind: b'M', size, va, owner: total, system };
}
