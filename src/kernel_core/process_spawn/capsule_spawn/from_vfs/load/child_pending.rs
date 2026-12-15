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

//! The children a spawn has admitted and not yet installed. A spawn counts
//! the live children of its parent and holds a place for its own child
//! under one lock, so two threads of one parent can not both pass the bound
//! on the same count. The place is given back when the `Hold` is dropped,
//! after the install, when the process table counts the child itself.
//! No kernel dependency: kernel_proofs spawn_bounds runs it with threads.

use spin::Mutex;

/// Spawns admitted and not yet installed, across all parents at once.
pub(crate) const IN_FLIGHT: usize = 64;

/// The parents with places held, and how many each holds.
pub(crate) struct Pending {
    at: [Option<(u32, usize)>; IN_FLIGHT],
}

impl Pending {
    pub(crate) const fn new() -> Self {
        Self { at: [None; IN_FLIGHT] }
    }

    /// The places `parent` holds now.
    pub(crate) fn count(&self, parent: u32) -> usize {
        self.at.iter().flatten().find(|(p, _)| *p == parent).map_or(0, |(_, n)| *n)
    }

    /// Hold one more place for `parent`; false when the table is full.
    fn take(&mut self, parent: u32) -> bool {
        if let Some((_, n)) = self.at.iter_mut().flatten().find(|(p, _)| *p == parent) {
            *n += 1;
            return true;
        }
        match self.at.iter_mut().find(|e| e.is_none()) {
            Some(free) => {
                *free = Some((parent, 1));
                true
            }
            None => false,
        }
    }

    /// Give back one place of `parent`; its entry is freed at zero.
    fn give(&mut self, parent: u32) {
        let Some(e) = self.at.iter_mut().find(|e| e.is_some_and(|(p, _)| p == parent)) else {
            return;
        };
        let left = e.map_or(0, |(_, n)| n.saturating_sub(1));
        *e = if left == 0 { None } else { Some((parent, left)) };
    }
}

/// One place held for a child of `parent`, given back on drop.
pub(crate) struct Hold<'a> {
    table: &'a Mutex<Pending>,
    parent: u32,
}

// Asked again by the tool form alone, on a development kernel.
#[cfg(any(test, feature = "nonos-dev-attest"))]
impl Hold<'_> {
    /// The parent the place is held for.
    pub(crate) fn parent(&self) -> u32 {
        self.parent
    }
}

impl Drop for Hold<'_> {
    fn drop(&mut self) {
        self.table.lock().give(self.parent);
    }
}

/// Count the live children of `parent` and the places held for it, under
/// the lock, and hold one more unless `refused` answers yes on the sum or
/// the table is full. Err carries the sum, for the line of the refusal.
pub(crate) fn reserve(
    table: &Mutex<Pending>,
    parent: u32,
    live: impl FnOnce() -> usize,
    refused: impl FnOnce(usize) -> bool,
) -> Result<Hold<'_>, usize> {
    let mut held = table.lock();
    let sum = live() + held.count(parent);
    if refused(sum) || !held.take(parent) {
        return Err(sum);
    }
    Ok(Hold { table, parent })
}

/// Whether the bound still admits the child of `hold`, asked again: the
/// live children and the places held for others than this one.
#[cfg(any(test, feature = "nonos-dev-attest"))]
pub(crate) fn still(
    hold: &Hold<'_>,
    live: impl FnOnce() -> usize,
    refused: impl FnOnce(usize) -> bool,
) -> bool {
    let held = hold.table.lock();
    let others = held.count(hold.parent).saturating_sub(1);
    !refused(live() + others)
}
