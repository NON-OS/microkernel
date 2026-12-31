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

use super::types::{File, OpenFd, Store, StoreError, StoreResult};

/*
 * A lookup was a walk of every entry, comparing names: a build making
 * thousands of names, and stating many more that are not there, paid the
 * whole store for each. `order` holds the places of `files` sorted by name,
 * the earlier place first where two share one, so a lookup is a binary
 * search that finds the entry the walk found. It holds places and no copy
 * of a name: a change moves small numbers and frees no block a name, which
 * a build that removes and renames by the thousand would pay the heap for.
 * Every change to `files` keeps it: `add`, `forget` and `reorder`.
 */
impl Store {
    pub(super) fn find(&self, path: &str) -> Option<usize> {
        let at = self.order.partition_point(|&i| self.files[i as usize].name.as_str() < path);
        let place = *self.order.get(at)? as usize;
        (self.files[place].name == path).then_some(place)
    }

    /// Adds `file` at the end of the entries, and to the order after those
    /// of its name.
    pub(super) fn add(&mut self, file: File) {
        let at = self.order.partition_point(|&i| self.files[i as usize].name <= file.name);
        self.order.insert(at, self.files.len() as u32);
        self.files.push(file);
    }

    /// The order without the entry just removed from `place`: those after it
    /// have moved down by one.
    pub(super) fn forget(&mut self, place: usize) {
        let place = place as u32;
        self.order.retain(|&i| i != place);
        self.order.iter_mut().filter(|i| **i > place).for_each(|i| *i -= 1);
    }

    /// The order again, after a tree was removed or entries were renamed:
    /// nearly sorted already, which the sort takes in about one pass.
    pub(super) fn reorder(&mut self) {
        let files = &self.files;
        if self.order.len() != files.len() {
            self.order = (0..files.len() as u32).collect();
        }
        self.order
            .sort_by(|&a, &b| files[a as usize].name.cmp(&files[b as usize].name).then(a.cmp(&b)));
    }

    /// Whether `path` has an entry of its own, as mkdir reads it (EEXIST).
    pub fn exists(&self, path: &str) -> bool {
        self.find(path).is_some()
    }

    /// The name of every entry, for a walk that reads directories with no
    /// entry of their own from the names below them (parent_ready).
    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.files.iter().map(|f| f.name.as_str())
    }

    pub(super) fn entry(&self, fd: u32, owner_pid: u32) -> StoreResult<&OpenFd> {
        let idx = self.slot_of(fd).ok_or(StoreError::BadFd)?;
        match self.fds[idx].as_ref() {
            Some(e) if e.owner_pid == owner_pid => Ok(e),
            Some(_) => Err(StoreError::BadFd),
            None => Err(StoreError::BadFd),
        }
    }

    pub(super) fn slot_mut(&mut self, fd: u32, owner_pid: u32) -> StoreResult<&mut Option<OpenFd>> {
        let idx = self.slot_of(fd).ok_or(StoreError::BadFd)?;
        match self.fds[idx].as_ref() {
            Some(e) if e.owner_pid == owner_pid => Ok(&mut self.fds[idx]),
            Some(_) => Err(StoreError::BadFd),
            None => Err(StoreError::BadFd),
        }
    }
}
