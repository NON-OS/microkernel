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
//! The apps held until they are first opened, by boot name (held.rs keeps
//! the one list of them). An app stays held until its start succeeds: a
//! start refused for want of memory leaves it held, and the next open asks
//! again under its own name, rather than fall to a window instance of an
//! app whose first process never ran. Pure: kernel_proofs mounts it.

use alloc::vec::Vec;

pub(super) struct HeldList<E> {
    items: Vec<(&'static str, E)>,
}

impl<E: Copy> HeldList<E> {
    pub(super) const fn new() -> Self {
        HeldList { items: Vec::new() }
    }

    /// Hold `entry` as `name`; a name held already is held once.
    pub(super) fn hold(&mut self, name: &'static str, entry: E) {
        if !self.items.iter().any(|(n, _)| *n == name) {
            self.items.push((name, entry));
        }
    }

    /// The entry held as `name`, left held.
    pub(super) fn find(&self, name: &str) -> Option<E> {
        self.items.iter().find(|(n, _)| *n == name).map(|(_, e)| *e)
    }

    /// The start of `name` came to `pid`: held no more once it runs, still
    /// held when its start failed (0).
    pub(super) fn started(&mut self, name: &str, pid: u32) {
        if pid != 0 {
            self.items.retain(|(n, _)| *n != name);
        }
    }
}
