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

//! The place of a process in the core: its table opened when it is created and
//! closed when it ends, with its IPC state, so nothing it held or waited on
//! outlives it. `Formal.Cap` `exit` asks the table of a process to be empty and
//! the process running; `close` brings it there through `step`.

use alloc::vec::Vec;

use super::ipc::{Ipc, Notes, TState};
use super::step::step;
use super::types::{Call, Pid, Table};

/// Everything the core holds, as the kernel keeps it: every process
/// table, the IPC state of every thread, the word of every notification, the clock.
pub struct Held {
    pub tables: Vec<Table>,
    pub ipc: Ipc,
    pub notes: Notes,
    pub clock: u64,
}

impl Held {
    /// Nothing held, room for `endpoints` endpoints and `notifications`
    /// notifications. The clock starts at 1.
    pub fn new(endpoints: usize, notifications: usize) -> Held {
        Held { tables: Vec::new(), ipc: Ipc::new(0, endpoints), notes: Notes::new(notifications), clock: 1 }
    }
}

/// Open `pid` table: `capacity` slots (at most `SLOTS`) under class
/// `mask`, empty, and its IPC state as those of a new process. A pid reused after
/// a close starts clean.
pub fn open(h: &mut Held, pid: Pid, mask: u64, capacity: usize) {
    let i = pid as usize;
    if h.tables.len() <= i {
        h.tables.resize(i + 1, Table::EMPTY);
    }
    h.tables[i] = Table::new(mask, capacity);
    h.ipc.reset(pid);
}

/// Close `pid` table. Every capability it holds is deleted through
/// `step`, so each one derived from it hangs off that capability
/// parent, as Delete promises; a thread blocked through a slot now empty
/// runs again and leaves its queue; whoever waits for a reply it owed is
/// released, and so is its own wait for one. Then the table is a dead one.
/// A second close of the same pid does nothing.
pub fn close(h: &mut Held, pid: Pid) {
    let i = pid as usize;
    if i >= h.tables.len() || !h.tables[i].live {
        return;
    }
    let mut slot = 1;
    while slot < h.tables[i].slots.len() {
        if h.tables[i].slots[slot].is_some() {
            let _ = step(&mut h.tables, &mut h.clock, pid, Call::Delete { slot: slot as u32 });
        }
        slot += 1;
    }
    let _ = super::ipc::cancel_gone(&h.tables, &mut h.ipc);
    h.ipc.reach(pid);
    /*
     * A server owes one reply at a time (receive refuses OwesReply), so the
     * one caller waiting on the reply of this pid is the one reply_to names.
     */
    if let Some(caller) = h.ipc.reply_to[i].take() {
        h.ipc.th[caller as usize] = TState::Running;
    }
    h.ipc.reset(pid);
    h.tables[i] = Table::EMPTY;
}
