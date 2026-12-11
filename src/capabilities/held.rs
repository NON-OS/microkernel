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

use super::core::life::{close, open, Held};
use super::core::{step, Call, CapError, Handle, Pid};

/// Slots the table of a process opens with: 40 bytes each, 2,560 in all.
/// Handle 0 is never used, so 63 capabilities.
pub const OPEN_SLOTS: usize = 64;

static HELD: Mutex<Option<Held>> = Mutex::new(None);

/// Open `pid` table under the class mask `classes`, the process
/// capability word: the 44-bit catalogue is the class mask of the target model.
pub fn open_process(pid: Pid, classes: u64) {
    let mut g = HELD.lock();
    let held = g.get_or_insert_with(|| Held::new(0, 0));
    open(held, pid, classes, OPEN_SLOTS);
}

/// Close `pid` table and its IPC state; a second call does nothing.
pub fn close_process(pid: Pid) {
    if let Some(held) = HELD.lock().as_mut() {
        close(held, pid);
    }
}

/// Carry out `call` for the process `caller` through the one entry of the core.
/// NoCaller before any process has a table.
pub fn run(caller: Pid, call: Call) -> Result<(), CapError> {
    let mut g = HELD.lock();
    let held = g.as_mut().ok_or(CapError::NoCaller)?;
    step(&mut held.tables, &mut held.clock, caller, call)
}

/// The kind, rights and badge of the capability at `caller` handle `h`,
/// or None for an empty or invalid slot.
pub fn identify(caller: Pid, h: Handle) -> Option<(u8, u16, u64)> {
    let g = HELD.lock();
    let held = g.as_ref()?;
    let t = held.tables.get(caller as usize)?;
    if !t.live || h == 0 {
        return None;
    }
    let k = (*t.slots.get(h as usize)?)?;
    Some((k.kind, k.rights, k.badge))
}
