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
//! gives for its name, its tree meeting the others only as directories,
//! or the bundle is refused whole. A part is mounted once, for all.

use alloc::vec::Vec;

use nonos_toolchain_bundle::{meet, Given, Kind, Table};

use super::shelf::{Mounted, Slot, State};
use super::start::Start;
use super::table_read::Why;
use crate::store::StoreError;

impl State {
    /// Bundle `i` mounted, or why not: EIO for a bundle refused, EAGAIN
    /// while the kernel gives no answer, at most one try a second.
    pub(super) fn mount(&mut self, i: usize) -> Result<(), StoreError> {
        let table = match self.start(i)? {
            Start::Done => return Ok(()),
            Start::Read => self.load(i).map_err(|why| self.failed(i, why))?,
            Start::Held(table) => table,
        };
        match self.parts(i, &table) {
            Ok(parts) => self.keep(i, Mounted { table, parts }),
            Err(Why::Later(e)) => {
                self.wait(i, table);
                Err(e)
            }
            Err(why @ Why::Refused(_)) => {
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

    /// Bundle `j` mounted to serve as a part: one with parts of its own,
    /// however it was mounted, refuses the bundle that names it.
    fn part(&mut self, j: usize) -> Result<(), Why> {
        let nested = Why::Refused("a part that names a part");
        if let Some(Slot::Mounted(m)) = self.slots.get(j) {
            return if m.parts.is_empty() { Ok(()) } else { Err(nested) };
        }
        match self.start(j) {
            Ok(Start::Read) => {}
            Ok(Start::Done) => return Ok(()),
            Ok(Start::Held(table)) => {
                self.wait(j, table);
                return Err(nested);
            }
            Err(StoreError::Io) => return Err(Why::Refused("a part refused")),
            Err(e) => return Err(Why::Later(e)),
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
            return Err(nested);
        }
        self.keep(j, Mounted { table, parts: Vec::new() }).map_err(Why::Later)
    }
}
