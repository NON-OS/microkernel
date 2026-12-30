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

//! Recording an munmap: the system and the bytes of the process come down, and
//! an event goes in the ring. The first unmaps of a program are said on the
//! serial console, each a line; the rest are counted and said in one line
//! when the program ends (munmap_rule.rs). The count is kept on the block of
//! the process (process/core/pcb_mapped.rs).

use core::sync::atomic::Ordering;

use super::munmap_rule::{said, unsaid, SAID_PER_PROGRAM};
use super::state::{holder, Event, EVENTS, EVENT_CAP, EVENT_CURSOR, SYSTEM_BYTES};

pub(crate) fn record_munmap(pid: u32, size: usize, va: u64) {
    let size = size as u64;
    let old = SYSTEM_BYTES
        .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |v| Some(v.saturating_sub(size)))
        .unwrap_or_else(|v| v);
    let system = old.saturating_sub(size);
    // Counted on the block of its program, so every program has its count
    // and only its first unmaps are said. One gone from the table is said.
    let (total, say) = match holder(pid) {
        Some(owner) => {
            let (total, before) = owner.mapped.unmapped(size);
            (total, said(before))
        }
        None => (0, true),
    };
    let idx = EVENT_CURSOR.fetch_add(1, Ordering::Relaxed) % EVENT_CAP;
    EVENTS.lock()[idx] = Event { pid, kind: b'U', size, va, owner: total, system };
    if !say {
        return;
    }
    let mut l = crate::sys::serial::Line::new();
    l.str(b"[MUNMAP] pid=").hex(pid as u64).str(b" name=");
    match crate::process::core::PROCESS_TABLE.find_by_pid(pid) {
        Some(pcb) => l.who(pcb.name.lock().as_bytes()),
        None => l.str(b"unknown"),
    };
    l.str(b" size=").hex(size).str(b" va=").hex(va).str(b" total_pid=").hex(total);
    l.str(b" total_system=").hex(system).end();
}

/// `pid` has ended: what its block still held goes back to the system total,
/// as its address space does, and the unmaps no line said are said in one,
/// with the name it ran under.
pub(crate) fn program_ended(pid: u32) {
    let Some(pcb) = crate::process::core::PROCESS_TABLE.find_by_pid(pid) else {
        return;
    };
    let (held, unmaps) = pcb.mapped.take();
    let _ = SYSTEM_BYTES
        .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |v| Some(v.saturating_sub(held)));
    let more = unsaid(unmaps);
    if more == 0 {
        return;
    }
    let mut l = crate::sys::serial::Line::new();
    l.str(b"[MUNMAP] pid=").hex(pid as u64).str(b" name=");
    l.who(pcb.name.lock().as_bytes());
    l.str(b" ended: ").dec(u64::from(more)).str(b" unmaps after the first ");
    l.dec(u64::from(SAID_PER_PROGRAM)).str(b" not said").end();
}
