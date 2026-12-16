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

//! CPU time through the table: charging a thread, and reading a thread or
//! its whole group, each under the read lock (see `core::cpu_time`).

use super::super::cpu_time::group_ns;
use super::super::types::Pid;
use super::types::ProcessTable;

impl ProcessTable {
    /// Add `ns` to the time `pid` ran; nothing if it has left the table.
    ///
    /// Called from the switch path, which reads this table already: a writer
    /// holds interrupts off and never switches, so a CPU here holds no write
    /// lock, and a reader never waits behind one that does not end. The tick
    /// drain writes from interrupt context only from user mode or the halt,
    /// and no caller of this is either (`accounting::cpu_clock`).
    pub fn charge_cpu(&self, pid: Pid, ns: u64) {
        if let Some(p) = self.inner.read().iter().find(|p| p.pid == pid) {
            p.cpu_time.charge(ns);
        }
    }

    /// The time `pid` ran, or that of its whole thread group with `group`:
    /// its members in the table, zombies included, and what those that left
    /// it handed on. None when `pid` is not in the table.
    pub fn cpu_ns(&self, pid: Pid, group: bool) -> Option<u64> {
        let table = self.inner.read();
        let me = table.iter().find(|p| p.pid == pid)?;
        if !group {
            return Some(me.cpu_time.ran_ns());
        }
        let rows = table.iter().map(|p| (p.thread_group_id(), &p.cpu_time));
        Some(group_ns(me.thread_group_id(), rows))
    }
}
