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


//! Reading and writing one slot. A slot outside the tables, at handle 0 or
//! past the end of the table, or in the table of a dead process holds nothing and
//! takes no write.

use super::links::{at, link, unlink};
use super::types::{Cap, Handle, Pid, SlotRef, Table};

/// Whether `h` indexes a usable slot of `pid` table: a live table, not
/// handle 0, and before the end of the table.
pub(super) fn handle_ok(tables: &[Table], pid: Pid, h: Handle) -> bool {
    live(tables, pid) && h != 0 && (h as usize) < tables[pid as usize].slots.len()
}

/// Whether `pid` names a live table.
pub(super) fn live(tables: &[Table], pid: Pid) -> bool {
    (pid as usize) < tables.len() && tables[pid as usize].live
}

/// Whether `pid` class mask admits a capability of class `class`.
pub(super) fn admits(tables: &[Table], pid: Pid, class: u8) -> bool {
    live(tables, pid) && class < 64 && (tables[pid as usize].mask >> class) & 1 == 1
}

/// The capability at `s`, if any.
pub(super) fn get(tables: &[Table], s: SlotRef) -> Option<Cap> {
    if !handle_ok(tables, s.pid, s.handle) {
        return None;
    }
    tables[s.pid as usize].slots[s.handle as usize]
}

/// Write `v` at `s`, keeping the derivation index: the old occupant
/// leaves the list of its parent and the new one joins its own. A slot cleared
/// here heads no list: its children were moved first (`reparent`). A slot
/// that `get` cannot read is left alone.
pub(super) fn put(tables: &mut [Table], s: SlotRef, v: Option<Cap>) {
    if !handle_ok(tables, s.pid, s.handle) {
        return;
    }
    if tables[s.pid as usize].slots[s.handle as usize].is_some() {
        unlink(tables, s);
    }
    tables[s.pid as usize].slots[s.handle as usize] = v;
    if v.is_some() {
        link(tables, s);
    }
}

/// Every capability whose parent is `from` hangs off `to` instead: `from`
/// list is walked, each child re-pointed and put on `to` list. The work is
/// the number of children.
pub(super) fn reparent(tables: &mut [Table], from: SlotRef, to: Option<SlotRef>) {
    while let Some(c) = at(tables, from).first {
        unlink(tables, c);
        if let Some(k) = tables[c.pid as usize].slots[c.handle as usize] {
            tables[c.pid as usize].slots[c.handle as usize] = Some(Cap { parent: to, ..k });
        }
        link(tables, c);
    }
}
