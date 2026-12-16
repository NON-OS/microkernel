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

//! `ProcessTable::terminate_process`: removes a PCB from the table with
//! interrupts masked, marks it terminated, hands its CPU time to its group,
//! drops it with interrupts back on, and removes it from the run queue.

use super::super::cpu_time::heir;
use super::super::types::{Pid, ProcessState};
use super::types::ProcessTable;

impl ProcessTable {
    pub fn terminate_process(&self, pid: Pid) -> Result<(), &'static str> {
        /* Interrupts off while the write lock is held: see types.rs. */
        let removed = {
            let _irq = crate::interrupts::disable_interrupts_guard();
            let mut inner = self.inner.write();
            let pos = inner.iter().position(|p| p.pid == pid);
            pos.map(|pos| {
                *inner[pos].state.lock() = ProcessState::Terminated(0);
                let gone = inner.remove(pos);
                /* Under this lock, so no reader of the group sees it twice or not at all. */
                let rest = inner.iter().map(|p| (p.pid, p.thread_group_id(), &p.cpu_time));
                if let Some(heir) = heir(gone.thread_group_id(), rest) {
                    heir.inherit(&gone.cpu_time);
                }
                gone
            })
        };
        let Some(pcb) = removed else {
            return Err("Process not found");
        };
        /*
         * The last reference may be this one, and freeing it takes the heap
         * lock, so it is dropped here with interrupts back on.
         */
        drop(pcb);
        crate::sched::remove_from_run_queue(pid);
        /*
         * The registry states what is running, so a process that has stopped
         * must leave it or every later attestation overstates the machine.
         */
        crate::security::attest_registry::forget_attested(pid);
        Ok(())
    }
}
