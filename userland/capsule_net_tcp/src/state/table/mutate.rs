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

//! Table changes: `insert` within TABLE_CAP (reclaiming a TIME-WAIT) and
//! MAX_CONN_PER_PID per owner excluding TIME-WAIT, removal and accept queuing.

use crate::tcp::{State, Tcb, MAX_CONN_PER_PID};

use super::types::{Table, TableError, TABLE_CAP};
use crate::state::Entry;

pub fn quota_ok(owner_count: usize, cap: usize) -> bool {
    owner_count < cap
}

impl Table {
    /// the connections of the project, less those in TIME-WAIT, which the stack
    /// keeps after the project closed them (`linger.rs`).
    pub fn count_owned(&self, owner: u32) -> usize {
        self.entries
            .iter()
            .filter(|e| e.owner_pid == owner && e.tcb.state != State::TimeWait)
            .count()
    }

    pub fn insert(&mut self, owner: u32, parent: u32, tcb: Tcb) -> Result<u32, TableError> {
        if self.entries.len() >= TABLE_CAP && !self.reclaim_time_wait() {
            return Err(TableError::Full);
        }
        if !quota_ok(self.count_owned(owner), MAX_CONN_PER_PID) {
            return Err(TableError::Full);
        }
        let handle = self.next_handle;
        self.next_handle = self.next_handle.wrapping_add(1).max(1);
        self.entries.push(Entry::new(owner, handle, parent, tcb));
        Ok(handle)
    }

    pub fn remove(&mut self, owner: u32, handle: u32) -> Result<(), TableError> {
        let idx = self
            .entries
            .iter()
            .position(|e| e.owner_pid == owner && e.handle == handle)
            .ok_or(TableError::NotFound)?;
        self.entries.swap_remove(idx);
        Ok(())
    }

    pub fn remove_by_handle(&mut self, handle: u32) {
        self.entries.retain(|e| e.handle != handle);
    }

    pub fn queue_accept(&mut self, parent: u32, child: u32) -> bool {
        match self.by_handle_mut(parent) {
            Some(p) => p.push_accept(child),
            None => false,
        }
    }

    pub fn is_idle(&self) -> bool {
        self.entries.is_empty() && self.timers.is_empty()
    }

    pub fn entries_mut(&mut self) -> &mut [Entry] {
        &mut self.entries
    }
}
