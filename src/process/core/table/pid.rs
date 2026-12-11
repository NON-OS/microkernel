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

//! Handing out process ids.

use super::super::types::Pid;
use super::types::PROCESS_TABLE;
use core::sync::atomic::{AtomicU32, Ordering};

static NEXT_PID: AtomicU32 = AtomicU32::new(1);

static PID_ALLOC_LOCK: spin::Mutex<()> = spin::Mutex::new(());

pub fn allocate_tid() -> Option<Pid> {
    /* The single serialized PID allocator. */
    let _guard = PID_ALLOC_LOCK.lock();
    let current = NEXT_PID.load(Ordering::SeqCst);
    /*
     * A pid whose capability table is open is taken: the table of a process stays
     * at the pid of its leader until its last thread ends, after the leader has
     * left the process table.
     */
    let taken = |p| PROCESS_TABLE.is_taken_pid(p) || crate::capabilities::held::holds(p);
    match super::pid_alloc::choose_pid(current, taken) {
        Some((pid, next)) => {
            NEXT_PID.store(next, Ordering::SeqCst);
            crate::process::exit::purge_for_new_pid(pid);
            Some(pid)
        }
        None => {
            crate::log::error!("[PROCESS] PID space exhausted");
            None
        }
    }
}
