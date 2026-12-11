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

//! The place of a process in the core: its table opened when it is created and closed when it ends, with
//! its IPC state, so nothing it held or waited on outlives it. `Formal.Cap` `exit` asks a
//! the table of the process to be empty and the process running; `close` brings it there through `step`.

use super::ipc::{cancel_gone, Ipc, Notes, TState};
use super::objects::Objects;
use super::slot::reparent;
use super::step::step;
use super::types::{Call, CapError, Pid, SlotRef, Table};
use super::waits::{Refused, Waits};
use alloc::vec::Vec;

/// Everything the core holds, as the kernel keeps it: the table of every process, every thread IPC
/// state, the word of every notification, the clock. `owners[p]` is the key of the process that opened
/// table `p`, one its threads share and a later process at the same pid does not, so a thread that
/// outlives its leader reaches the table of no other process.
pub struct Held {
    pub tables: Vec<Table>,
    pub owners: Vec<usize>,
    /// The pids of each open table process still running: the leader and every thread that
    /// joined. The table closes when the last one leaves.
    pub members: Vec<Vec<Pid>>,
    /// The endpoints and notifications made so far (core::make).
    pub objects: Objects,
    /// How many live objects each process made (core::quota).
    pub quota: super::quota::Quota,
    /// The threads inside an endpoint call or waiting on a notification.
    pub waits: Waits,
    pub ipc: Ipc,
    pub notes: Notes,
    pub clock: u64,
}

impl Held {
    /// Nothing held, room for `endpoints` endpoints and `notifications` notifications, set up by
    /// the caller and counted as made. The clock starts at 1.
    pub fn new(endpoints: usize, notifications: usize) -> Held {
        let preset = if endpoints > notifications { endpoints } else { notifications };
        Held {
            tables: Vec::new(),
            owners: Vec::new(),
            members: Vec::new(),
            objects: Objects::new(preset),
            quota: super::quota::Quota::new(),
            waits: Waits::new(),
            ipc: Ipc::new(0, endpoints),
            notes: Notes::new(notifications),
            clock: 1,
        }
    }

    /// Whether `pid` table is open and was opened by the process `key`.
    pub fn owned(&self, pid: Pid, key: usize) -> bool {
        let i = pid as usize;
        i < self.tables.len() && self.tables[i].live && self.owners[i] == key
    }
}

/// `call` for `pid`, if `key` is the process that opened its table; a thread whose process has
/// ended, its pid since reused, is NoCaller. The caller is a running thread, as every table step of
/// `Formal.Cap` asks of its caller. A step that empties slots (delete, move, revoke) cancels the
/// call of every thread blocked through one, as `Formal.Cap.cancelGone` does after `revoke`: with
/// IPC state per thread, the slot may be the one another thread of the same process is blocked
/// through.
pub fn run(h: &mut Held, pid: Pid, key: usize, call: Call) -> Result<(), Refused> {
    if !h.owned(pid, key) {
        return Err(Refused::Cap(CapError::NoCaller));
    }
    step(&mut h.tables, &mut h.clock, pid, call).map_err(Refused::Cap)?;
    if empties(call) {
        cancel_gone(&h.tables, &mut h.ipc);
    }
    Ok(())
}

/// Whether `call` may leave a slot empty that held a capability.
pub fn empties(call: Call) -> bool {
    matches!(call, Call::Delete { .. } | Call::Move { .. } | Call::Revoke { .. })
}

/// Open `pid` table for the process `key`: `capacity` slots (at most `SLOTS`) under class `mask`,
/// empty, and its IPC state as those of a new process. A pid reused after a close starts clean.
pub fn open(h: &mut Held, pid: Pid, key: usize, mask: u64, capacity: usize) {
    let i = pid as usize;
    if h.tables.len() <= i {
        h.tables.resize(i + 1, Table::EMPTY);
        h.owners.resize(i + 1, 0);
        h.members.resize(i + 1, Vec::new());
    }
    h.tables[i] = Table::new(mask, capacity);
    h.owners[i] = key;
    h.members[i] = alloc::vec![pid];
    h.ipc.reset(pid);
    h.ipc.space[i] = pid;
    h.waits.clear(pid);
    h.quota.forget(pid);
}

/// Close `pid` table. Every capability it holds is deleted through `step`, so each one derived
/// from it hangs off the parent of that capability, as Delete promises; a thread blocked through a
/// slot now empty runs again and leaves its queue; whoever waits for a reply it owed is released,
/// and so is its own wait for one. Then the table is a dead one. Only the process that opened it
/// closes it: a thread of it ending, or a stale close after the pid was reused, does nothing. So
/// does a second close.
pub fn close(h: &mut Held, pid: Pid, key: usize) {
    let i = pid as usize;
    if !h.owned(pid, key) {
        return;
    }
    let mut slot = 1;
    while slot < h.tables[i].slots.len() {
        if let Some(k) = h.tables[i].slots[slot] {
            /*
             * A Delete of an occupied slot of a live table is refused only when
             * the step clock is spent, which delete_succeeds and close_loop_spec
             * rule out while clock + slots <= u64::MAX. Kept as defence: the slot
             * goes all the same, its children hanging off its parent as in Delete.
             */
            if step(&mut h.tables, &mut h.clock, pid, Call::Delete { slot: slot as u32 }).is_err() {
                let at = SlotRef { pid, handle: slot as u32 };
                if !reparent(&mut h.tables, at, k.parent) {
                    super::slot::adopt_all(&mut h.tables, at, k.parent);
                }
                super::slot::put(&mut h.tables, SlotRef { pid, handle: slot as u32 }, None);
            }
        }
        slot += 1;
    }
    let _ = cancel_gone(&h.tables, &mut h.ipc);
    h.ipc.reach(pid);
    // A server owes one reply at a time (receive refuses OwesReply), so the one caller waiting on
    // the reply of this pid is the one reply_to names.
    if let Some(caller) = h.ipc.reply_to[i].take() {
        h.ipc.th[caller as usize] = TState::Running;
    }
    h.ipc.reset(pid);
    h.ipc.space[i] = super::ipc::NO_TABLE;
    h.waits.clear(pid);
    h.tables[i] = Table::EMPTY;
    h.owners[i] = 0;
    h.members[i] = Vec::new();
    h.quota.forget(pid);
}
