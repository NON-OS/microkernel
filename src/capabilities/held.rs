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

//! The state of the capability core as the running kernel holds it: one lock
//! around every table, the IPC state of every thread, every notification word
//! and the step clock (`core::life::Held`). The table of a process is opened
//! when the process table takes it and closed when it ends. Nothing else
//! is locked while this lock is held, so it is a leaf and orders after
//! every other lock.

use spin::Mutex;

use alloc::vec::Vec;

use super::core::life::{empties, open, run as run_as, Held};
use super::core::member::{join, leave};
use super::core::notice::released as stir;
use super::core::waits::Refused;
use super::core::{Call, CapError, Handle, Pid};
use crate::process::nonos_core::ProcessControlBlock;

/// Slots the table of a process opens with: 40 bytes each, 2,560 in all.
/// Handle 0 is never used, so 63 capabilities.
pub const OPEN_SLOTS: usize = 64;

static HELD: Mutex<Option<Held>> = Mutex::new(None);

/// The key of the process `pcb` belongs to: the address of the mmap
/// allocator the process and every thread of it share. A thread keeps it
/// alive after its leader exits, and a process at a reused pid gets a new
/// one, so the key names one process for as long as any of it runs.
pub fn key_of(pcb: &ProcessControlBlock) -> usize {
    alloc::sync::Arc::as_ptr(&pcb.mmap_va) as usize
}

/// Open `pid` table for the process `key` under the class mask
/// `classes`, the capability word of the process: the 44-bit catalogue is the
/// the class mask of target model.
/// False, the table left closed and serial saying why, when there is no
/// room for it (core::room): the spawn is then refused.
#[must_use]
pub fn open_process(pid: Pid, key: usize, classes: u64) -> bool {
    let mut g = HELD.lock();
    let held = g.get_or_insert_with(|| Held::new(0, 0));
    if !super::core::room::room_open(held, pid, OPEN_SLOTS) {
        drop(g);
        let mut l = crate::sys::serial::Line::new();
        l.str(b"[CAP] no memory for the capability table of pid ").dec(pid as u64);
        l.str(b": the spawn is refused").end();
        return false;
    }
    open(held, pid, key, classes, OPEN_SLOTS);
    true
}

/// The process `key`, whose table is at `group`, now holds the capability
/// word `classes`: the class mask of its table follows, and a class it no longer
/// holds leaves the table (core::mask). Taken under caps' MUTATE: HELD is a
/// leaf, so that order is the only one. A thread whose call went with a
/// removed slot is woken.
pub fn set_class_mask(group: Pid, key: usize, classes: u64) {
    let woken = with(|h| {
        let gone = super::core::mask::set_mask(h, group, key, classes);
        if gone > 0 {
            stir(h)
        } else {
            Vec::new()
        }
    });
    wake(woken.unwrap_or_default());
}

/// Thread `tid` joins its process `key`, whose table is at `group`. False,
/// serial saying why, when there is no room for it (core::room): the thread
/// is then not started.
#[must_use]
pub fn join_thread(group: Pid, key: usize, tid: Pid) -> bool {
    let mut g = HELD.lock();
    let Some(held) = g.as_mut() else { return true };
    if !super::core::room::room_join(held, group, tid) {
        drop(g);
        let mut l = crate::sys::serial::Line::new();
        l.str(b"[CAP] no memory for thread ").dec(tid as u64);
        l.str(b" in the capability table: it is not started").end();
        return false;
    }
    join(held, group, key, tid);
    true
}

/// `pid`, of the process `key` whose table is at `group`, ends. The table
/// closes when the last of the pids of the process has ended; a second call for
/// the same pid, or a stale one after the pid was reused, does nothing.
/// A thread inside a call to this process, or waiting on a reply it owed,
/// is woken to find the call cancelled.
pub fn leave_process(group: Pid, key: usize, pid: Pid) {
    let woken = with(|h| {
        leave(h, group, key, pid);
        stir(h)
    });
    wake(woken.unwrap_or_default());
    super::undelivered::forget(pid);
}

/// Carry out `call` on `caller` table for the process `key`, through the
/// the one entry of core. NoCaller when that process holds no open table. A
/// thread whose call a delete, move or revoke cancelled is woken.
/// Why a table step did not run: the core refused it, or a step that
/// empties slots had no room for the list of threads it wakes (core::room).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunFail {
    Refused(Refused),
    NoMemory,
}

pub fn run(caller: Pid, key: usize, call: Call) -> Result<(), RunFail> {
    let (done, woken) = with(|h| {
        if empties(call) && !super::core::room::room_woken(h) {
            return (Err(RunFail::NoMemory), Vec::new());
        }
        let done = run_as(h, caller, key, call).map_err(RunFail::Refused);
        let woken = if done.is_ok() && empties(call) { stir(h) } else { Vec::new() };
        (done, woken)
    })
    .unwrap_or((Err(RunFail::Refused(Refused::Cap(CapError::NoCaller))), Vec::new()));
    wake(woken);
    done
}

/// `f` on the state of the core under its lock; None before any table opened.
/// Nothing is woken under the lock: `f` returns the threads to wake and the
/// caller passes them to `wake` after.
pub(super) fn with<R>(f: impl FnOnce(&mut Held) -> R) -> Option<R> {
    HELD.lock().as_mut().map(f)
}

/// Wake each thread, outside the lock.
pub(super) fn wake(threads: impl IntoIterator<Item = Pid>) {
    for t in threads {
        crate::sched::wake_process(t);
    }
}

/// The kind, rights and badge of the capability at `caller` handle `h`,
/// for the process `key`; None for an empty or invalid slot or a table the
/// process does not hold.
pub fn identify(caller: Pid, key: usize, h: Handle) -> Option<(u8, u16, u64)> {
    let g = HELD.lock();
    let held = g.as_ref()?;
    if !held.owned(caller, key) || h == 0 {
        return None;
    }
    let k = (*held.tables[caller as usize].slots.get(h as usize)?)?;
    Some((k.kind, k.rights, k.badge))
}

/// Whether `pid` capability table is open: the pid allocator keeps such
/// a pid from a new process while the threads of the old one still run.
pub fn holds(pid: Pid) -> bool {
    HELD.lock().as_ref().is_some_and(|h| h.tables.get(pid as usize).is_some_and(|t| t.live))
}
