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
//! when the program ends (munmap_rule.rs).

use core::sync::atomic::Ordering;

use super::munmap_rule::{said, unsaid, SAID_PER_PROGRAM};
use super::state::{
    Event, Owner, EVENTS, EVENT_CAP, EVENT_CURSOR, OWNERS, OWNER_ZERO, SYSTEM_BYTES,
};

pub(crate) fn record_munmap(pid: u32, size: usize, va: u64) {
    let size = size as u64;
    let old = SYSTEM_BYTES
        .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |v| Some(v.saturating_sub(size)))
        .unwrap_or_else(|v| v);
    let system = old.saturating_sub(size);
    let mut total = 0;
    // A program with no place in the table is said each time, as before.
    let mut say = true;
    {
        let mut owners = OWNERS.lock();
        let slot = match owners.iter().position(|o| o.pid == pid) {
            Some(at) => Some(at),
            None => owners.iter().position(|o| o.pid == 0).inspect(|&at| {
                owners[at] = Owner { pid, ..OWNER_ZERO };
            }),
        };
        if let Some(owner) = slot.map(|at| &mut owners[at]) {
            owner.bytes = owner.bytes.saturating_sub(size);
            total = owner.bytes;
            say = said(owner.unmaps);
            owner.unmaps = owner.unmaps.saturating_add(1);
        }
    }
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

/// `pid` has ended: its place in the table is given up, and the unmaps no
/// line said are said in one, with the name it ran under.
pub(crate) fn program_ended(pid: u32) {
    let unmaps = {
        let mut owners = OWNERS.lock();
        match owners.iter_mut().find(|o| o.pid == pid) {
            Some(owner) => core::mem::replace(owner, OWNER_ZERO).unmaps,
            None => return,
        }
    };
    let more = unsaid(unmaps);
    if more == 0 {
        return;
    }
    let mut l = crate::sys::serial::Line::new();
    l.str(b"[MUNMAP] pid=").hex(pid as u64).str(b" name=");
    match crate::process::core::PROCESS_TABLE.find_by_pid(pid) {
        Some(pcb) => l.who(pcb.name.lock().as_bytes()),
        None => l.str(b"unknown"),
    };
    l.str(b" ended: ").dec(u64::from(more)).str(b" unmaps after the first ");
    l.dec(u64::from(SAID_PER_PROGRAM)).str(b" not said").end();
}
