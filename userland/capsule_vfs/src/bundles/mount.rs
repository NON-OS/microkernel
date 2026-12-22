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

//! A bundle mounted with its parts (adr/0024 format, Parts): each part a
//! listed bundle with no parts of its own, its root the one the kernel
//! gives for its name, its tree meeting the others only as directories.
//! Anything else refuses the bundle whole; it is never served without a
//! part. A part is mounted once, whichever bundle names it first.

use alloc::vec::Vec;

use nonos_toolchain_bundle::{meet, Given, Kind, Table, TABLE_BUDGET};

use super::shelf::{recent, Mounted, Slot, State};
use super::table_read::{read_table, Why};
use crate::store::StoreError;

impl State {
    /// Bundle `i` mounted, or why not: EIO for a bundle refused, EAGAIN
    /// while the kernel gives no answer, at most one try a second.
    pub(super) fn mount(&mut self, i: usize) -> Result<(), StoreError> {
        match self.slots.get(i) {
            Some(Slot::Mounted(_)) => return Ok(()),
            Some(Slot::Refused) | None => return Err(StoreError::Io),
            Some(Slot::Unmounted { tried_ms: Some(t) }) if recent(*t) => {
                return Err(StoreError::WouldBlock)
            }
            Some(Slot::Unmounted { .. }) => {}
        }
        let table = self.load(i).map_err(|why| self.failed(i, why))?;
        match self.parts(i, &table) {
            Ok(parts) => {
                self.slots[i] = Slot::Mounted(Mounted { table, parts });
                Ok(())
            }
            Err(why) => {
                self.release(&table);
                Err(self.failed(i, why))
            }
        }
    }

    /// The parts `table` names, each mounted, and the tree they make with it.
    fn parts(&mut self, i: usize, table: &Table) -> Result<Vec<usize>, Why> {
        let index = table.index();
        let mut parts = Vec::new();
        for e in (0..index.len()).filter_map(|k| index.get(k)).filter(|e| e.kind == Kind::Part) {
            let listing = self.listing.as_deref().unwrap_or(&[]);
            let found = listing.iter().position(|l| l.name.as_str() == e.path);
            let j = found.filter(|&j| j != i).ok_or(Why::Refused("a part no list holds"))?;
            self.part(j)?;
            parts.push(j);
        }
        let listing = self.listing.as_deref().unwrap_or(&[]);
        let mut given = Vec::new();
        for &j in &parts {
            let (Some(Slot::Mounted(m)), Some(l)) = (self.slots.get(j), listing.get(j)) else {
                return Err(Why::Refused("a part not mounted"));
            };
            given.push(Given { index: m.table.index(), root: l.root });
        }
        meet(&index, &given).map_err(|_| Why::Refused("its parts"))?;
        Ok(parts)
    }

    /// Bundle `j` mounted to serve as a part: one with parts of its own is
    /// left unmounted and refuses the bundle that names it.
    fn part(&mut self, j: usize) -> Result<(), Why> {
        match self.slots.get(j) {
            Some(Slot::Mounted(_)) => return Ok(()),
            Some(Slot::Refused) | None => return Err(Why::Refused("a part refused")),
            Some(Slot::Unmounted { tried_ms: Some(t) }) if recent(*t) => {
                return Err(Why::Later(StoreError::WouldBlock))
            }
            Some(Slot::Unmounted { .. }) => {}
        }
        let table = match self.load(j) {
            Ok(table) => table,
            Err(Why::Refused(why)) => {
                self.refuse(j, why);
                return Err(Why::Refused("a part refused"));
            }
            Err(Why::Later(e)) => return Err(Why::Later(self.failed(j, Why::Later(e)))),
        };
        let index = table.index();
        if (0..index.len()).filter_map(|k| index.get(k)).any(|e| e.kind == Kind::Part) {
            self.release(&table);
            return Err(Why::Refused("a part that names a part"));
        }
        self.slots[j] = Slot::Mounted(Mounted { table, parts: Vec::new() });
        Ok(())
    }

    /// The table of bundle `i`, counted against the budget from here.
    fn load(&mut self, i: usize) -> Result<Table, Why> {
        let budget = usize::try_from(TABLE_BUDGET).unwrap_or(usize::MAX);
        let room = budget.saturating_sub(self.held);
        let listing = self.listing.as_deref().unwrap_or(&[]);
        let listed = listing.get(i).ok_or(Why::Refused("no such bundle"))?;
        let table = read_table(i, listed, room)?;
        self.held = self.held.saturating_add(table.held());
        Ok(table)
    }

    fn release(&mut self, table: &Table) {
        self.held = self.held.saturating_sub(table.held());
    }
}
