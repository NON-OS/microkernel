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

//! `ProcessTable` reads and inserts: `add` with interrupts masked, lookup
//! by pid (single, sorted batch, or try-lock), thread group and name checks,
//! pid liveness, and children of a parent.

use super::super::pcb::ProcessControlBlock;
use super::super::types::Pid;
use super::types::ProcessTable;
use alloc::{sync::Arc, vec::Vec};

impl ProcessTable {
    // Masked, because the timer walks this table: boot inserts with interrupts
    // on, and a tick taking the read side on this cpu would spin forever.
    pub fn add(&self, pcb: Arc<ProcessControlBlock>) {
        let _irq = crate::interrupts::disable_interrupts_guard();
        self.inner.write().push(pcb);
    }
    /// `add` of a child under the parent override `parent`, read in the
    /// same hold: the block back, not added, when that parent is gone, a
    /// zombie or terminated (enter.rs). The state of a process is taken
    /// under the table lock, the documented order.
    #[cfg(feature = "nonos-staged-load")]
    pub(crate) fn add_under(
        &self,
        pcb: Arc<ProcessControlBlock>,
        parent: Option<Pid>,
    ) -> Result<(), Arc<ProcessControlBlock>> {
        let _irq = crate::interrupts::disable_interrupts_guard();
        let mut table = self.inner.write();
        let live = |p: &Arc<ProcessControlBlock>| {
            use super::super::types::ProcessState::{Terminated, Zombie};
            !matches!(*p.state.lock(), Zombie(_) | Terminated(_))
        };
        if parent.is_some_and(|want| !table.iter().find(|p| p.pid == want).is_some_and(live)) {
            return Err(pcb);
        }
        table.push(pcb);
        Ok(())
    }
    pub fn get_all_processes(&self) -> Vec<Arc<ProcessControlBlock>> {
        self.inner.read().clone()
    }
    /// Whether any process in the table, a zombie included, belongs to
    /// thread group `tgid`.
    pub fn has_group(&self, tgid: Pid) -> bool {
        self.inner.read().iter().any(|p| p.thread_group_id() == tgid)
    }
    pub fn find_by_pid(&self, pid: Pid) -> Option<Arc<ProcessControlBlock>> {
        self.inner.read().iter().find(|p| p.pid == pid).cloned()
    }
    /// The blocks of the pids in `sorted`, ascending, in one pass over the
    /// table instead of one lookup per pid.
    pub fn find_sorted(&self, sorted: &[Pid]) -> Vec<Arc<ProcessControlBlock>> {
        let table = self.inner.read();
        table.iter().filter(|p| sorted.binary_search(&p.pid).is_ok()).cloned().collect()
    }
    /// `find_by_pid` for a caller that must not wait: None when the table is
    /// being written, Some(None) when the pid is not in it.
    pub fn try_find_by_pid(&self, pid: Pid) -> Option<Option<Arc<ProcessControlBlock>>> {
        Some(self.inner.try_read()?.iter().find(|p| p.pid == pid).cloned())
    }
    /// Whether `pid` names a process in the table, or the thread group of
    /// one: a leader reaped while its threads run on leaves its pid as their
    /// tgid, and a new process given that pid would join their group.
    pub fn is_taken_pid(&self, pid: Pid) -> bool {
        self.inner.read().iter().any(|p| p.pid == pid || p.thread_group_id() == pid)
    }
    /// Calls `f` on each record under the read lock, allocating nothing:
    /// for a caller on the switch path, which must not take the heap lock.
    pub fn each(&self, mut f: impl FnMut(&ProcessControlBlock)) {
        self.inner.read().iter().for_each(|p| f(p));
    }
    /// `each` for a caller that must not wait: false, and nothing visited,
    /// while the table is being written.
    pub fn try_each(&self, mut f: impl FnMut(&ProcessControlBlock)) -> bool {
        self.inner.try_read().map(|t| t.iter().for_each(|p| f(p))).is_some()
    }
    /// `each` on the way to power-off: false, and nothing visited, when a CPU
    /// still running keeps the table.
    pub(crate) fn each_to_stop(&self, mut f: impl FnMut(&ProcessControlBlock)) -> bool {
        let table = crate::smp::read_to_stop(&self.inner);
        table.map(|t| t.iter().for_each(|p| f(p))).is_some()
    }
    pub fn get_children_of(&self, parent_pid: Pid) -> Vec<Arc<ProcessControlBlock>> {
        self.inner.read().iter().filter(|p| p.parent_pid() == parent_pid).cloned().collect()
    }
    pub fn get_process(&self, pid: Pid) -> Option<Arc<ProcessControlBlock>> {
        self.find_by_pid(pid)
    }
}
