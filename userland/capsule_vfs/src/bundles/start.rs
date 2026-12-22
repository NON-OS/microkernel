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

//! Where a mount starts: done, refused, too soon after a try that got no
//! answer, a table to read, or the table read before while its parts were
//! not ready. That table is kept, still counted against the budget, so a
//! retry asks the kernel only for the parts and never reads a table twice.

use nonos_toolchain_bundle::{Table, TABLE_BUDGET};

use super::shelf::{Mounted, Slot, State};
use super::table_read::{read_table, Why};
use crate::store::StoreError;

pub(super) enum Start {
    Done,
    Read,
    Held(Table),
}

impl State {
    /// Where the mount of bundle `i` starts; EIO for a bundle refused,
    /// EAGAIN within a second of a try that got no answer.
    pub(super) fn start(&mut self, i: usize) -> Result<Start, StoreError> {
        let Some(slot) = self.slots.get_mut(i) else { return Err(StoreError::Io) };
        match slot {
            Slot::Mounted(_) => Ok(Start::Done),
            Slot::Refused => Err(StoreError::Io),
            Slot::Unmounted { tried_ms: Some(t) } | Slot::Waiting { tried_ms: t, .. }
                if recent(*t) =>
            {
                Err(StoreError::WouldBlock)
            }
            Slot::Unmounted { .. } => Ok(Start::Read),
            Slot::Waiting { .. } => {
                match core::mem::replace(slot, Slot::Unmounted { tried_ms: None }) {
                    Slot::Waiting { table, .. } => Ok(Start::Held(table)),
                    Slot::Mounted(_) | Slot::Unmounted { .. } | Slot::Refused => Ok(Start::Read),
                }
            }
        }
    }

    /// `table` kept for bundle `i` until its parts answer.
    pub(super) fn wait(&mut self, i: usize, table: Table) {
        match self.slots.get_mut(i) {
            Some(slot) => *slot = Slot::Waiting { table, tried_ms: now_ms() },
            None => self.release(&table),
        }
    }

    pub(super) fn keep(&mut self, i: usize, mounted: Mounted) -> Result<(), StoreError> {
        let Some(slot) = self.slots.get_mut(i) else {
            self.release(&mounted.table);
            return Err(StoreError::Io);
        };
        *slot = Slot::Mounted(mounted);
        Ok(())
    }

    /// The table of bundle `i`, counted against the budget from here.
    pub(super) fn load(&mut self, i: usize) -> Result<Table, Why> {
        let budget = usize::try_from(TABLE_BUDGET).unwrap_or(usize::MAX);
        let room = budget.saturating_sub(self.held);
        let listing = self.listing.as_deref().unwrap_or(&[]);
        let listed = listing.get(i).ok_or(Why::Refused("no such bundle"))?;
        let table = read_table(i, listed, room)?;
        self.held = self.held.saturating_add(table.held());
        Ok(table)
    }

    pub(super) fn release(&mut self, table: &Table) {
        self.held = self.held.saturating_sub(table.held());
    }
}

/// How long a list or a mount that got no answer waits before vfs asks the
/// kernel again, so a client asking in a loop costs a read a second.
const RETRY_MS: u64 = 1000;

/// Whether `then` is under `RETRY_MS` ago.
pub(super) fn recent(then: u64) -> bool {
    now_ms().saturating_sub(then) < RETRY_MS
}

pub(super) fn now_ms() -> u64 {
    u64::try_from(nonos_libc::mk_time_millis()).unwrap_or(0)
}
