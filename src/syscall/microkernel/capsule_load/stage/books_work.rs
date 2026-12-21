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

//! The work on an entry, one hold of the lock of the books per step (ADR
//! 0004, teardown page, the drain). A worker takes an entry no one owns and
//! becomes its owner; it zeroes a unit with the lock let go, then records the
//! progress and clears the owner. The owner of the last unit makes the entry
//! `Freed` in the hold that records it, frees the run with the lock let go
//! and settles it (`books_end.rs`): the run is freed once, never written after.

use super::super::stage_bounds::Pages;
use super::books::Books;
use super::entry::{Entry, Release, State, Worker};
use super::work::{Begin, End, Pick, Slot, Unit, UNIT_PAGES};

impl<P> Entry<P> {
    fn picked(&self, slot: Slot, pick: Pick) -> bool {
        self.owner.is_none()
            && match pick {
                Pick::AnyDying => self.state == State::Dying,
                Pick::DyingOf(token) => self.state == State::Dying && self.account.token() == token,
                Pick::Mine(at, serial) => {
                    at == slot && self.serial == serial && self.state == State::Live
                }
            }
    }

    fn next_unit(&self, slot: Slot) -> Option<Unit> {
        let start = self.run?;
        let pages = self.charged?.get().checked_sub(self.zeroed)?.min(UNIT_PAGES);
        (pages != 0).then_some(Unit { slot, serial: self.serial, start, from: self.zeroed, pages })
    }

    /// The one change to `Freed`, made by the worker that ends the zeroing.
    fn make_freed(&mut self, slot: Slot) -> Release {
        self.state = State::Freed;
        self.owner = None;
        Release { slot, serial: self.serial, run: self.run.zip(self.charged) }
    }
}

impl<P> Books<P> {
    /// Take the first entry `pick` allows and own its next unit; or make it
    /// `Freed` when nothing is left to zero.
    pub(crate) fn begin(&mut self, worker: Worker, pick: Pick) -> Begin {
        let mut found = self.slots.iter_mut().enumerate();
        let Some((slot, e)) = found.find_map(|(i, s)| {
            let slot = Slot::of(i)?;
            s.as_mut().filter(|e| e.picked(slot, pick)).map(|e| (slot, e))
        }) else {
            return Begin::Nothing;
        };
        match e.next_unit(slot) {
            Some(u) => {
                e.owner = Some(worker);
                Begin::Unit(u)
            }
            None => Begin::Free(e.make_freed(slot)),
        }
    }

    /// A unit `worker` owns that could not be zeroed: the entry made `Freed`
    /// with its run withheld from the allocator and counted in `lost`; the
    /// release, the frames of the run and the frames lost since boot.
    pub(crate) fn fault(&mut self, worker: Worker, u: &Unit) -> Option<(Release, Pages, usize)> {
        let e = self.slots.get_mut(u.slot.get()).and_then(Option::as_mut)?;
        let pages = e.charged.filter(|_| e.serial == u.serial && e.owner == Some(worker))?;
        let rel = Release { run: None, ..e.make_freed(u.slot) };
        self.lost = self.lost.saturating_add(pages.get());
        Some((rel, pages, self.lost))
    }

    /// Record a unit `worker` zeroed and clear its ownership; the release
    /// when it was the last. `Refused`, nothing recorded and nothing freed,
    /// for a unit `worker` does not own or recorded already.
    pub(crate) fn end(&mut self, worker: Worker, u: &Unit) -> End {
        let Some(e) = self.slots.get_mut(u.slot.get()).and_then(Option::as_mut) else {
            return End::Refused;
        };
        let done = e.zeroed.checked_add(u.pages).map(|z| z.min(e.charged.map_or(0, Pages::get)));
        let owned = e.serial == u.serial && e.owner == Some(worker) && e.zeroed == u.from;
        let Some(done) = done.filter(|_| owned) else { return End::Refused };
        e.zeroed = done;
        if e.next_unit(u.slot).is_none() {
            return End::Free(e.make_freed(u.slot));
        }
        e.owner = None;
        End::More
    }
}
