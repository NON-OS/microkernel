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

//! The places held for children admitted and not yet installed, one record
//! per place: the parent it counts against, the thread that holds it, and a
//! ticket no other place of the table has had. A `Hold` (child_place.rs)
//! gives back the place of its ticket alone, so a place its thread lost
//! never gives back another. The teardown of a thread gives back every
//! place the thread holds (`forget`): a thread killed while its spawn
//! yields never drops its `Hold`, and the table would keep the place until
//! the machine restarts. No kernel dependency: kernel_proofs spawn_bounds
//! runs it.

/// Places held at once, across all parents.
pub(crate) const PLACES: usize = 256;

#[derive(Clone, Copy)]
struct Place {
    parent: u32,
    thread: u32,
    ticket: u64,
}

/// Every place held now, and the ticket of the next.
pub(crate) struct Pending {
    at: [Option<Place>; PLACES],
    next: u64,
}

impl Pending {
    pub(crate) const fn new() -> Self {
        Self { at: [None; PLACES], next: 1 }
    }

    /// The places held for `parent` now.
    pub(crate) fn count(&self, parent: u32) -> usize {
        self.at.iter().flatten().filter(|p| p.parent == parent).count()
    }

    /// The places `thread` holds now.
    #[cfg(test)]
    pub(crate) fn held_by(&self, thread: u32) -> usize {
        self.at.iter().flatten().filter(|p| p.thread == thread).count()
    }

    /// Whether the place of `ticket` is held still.
    #[cfg(any(test, feature = "nonos-dev-attest"))]
    pub(crate) fn holds(&self, ticket: u64) -> bool {
        self.at.iter().flatten().any(|p| p.ticket == ticket)
    }

    /// Hold one more place for `parent`, by `thread`: its
    /// ticket, or None when every place is held.
    pub(super) fn take(&mut self, parent: u32, thread: u32) -> Option<u64> {
        let free = self.at.iter_mut().find(|e| e.is_none())?;
        let ticket = self.next;
        // One a spawn: 2^64 spawns never pass, so no ticket comes twice.
        self.next = self.next.wrapping_add(1);
        *free = Some(Place { parent, thread, ticket });
        Some(ticket)
    }

    /// Give back the place of `ticket`, if it is held still; never another.
    pub(super) fn give(&mut self, ticket: u64) {
        for e in self.at.iter_mut() {
            if e.is_some_and(|p| p.ticket == ticket) {
                *e = None;
            }
        }
    }

    /// Give back every place `thread` holds, at its teardown;
    /// how many it held.
    pub(crate) fn forget(&mut self, thread: u32) -> usize {
        let mut freed = 0;
        for e in self.at.iter_mut() {
            if e.is_some_and(|p| p.thread == thread) {
                *e = None;
                freed += 1;
            }
        }
        freed
    }
}
