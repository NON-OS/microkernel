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

//! The end of an entry: settled by the worker that made it `Freed`, once its
//! run is freed, in one hold that removes it and gives its charge back to its
//! class and its account. And the two reads of the books that change no
//! entry: the check at a pid handed out again and the idle line.

use super::super::stage_bounds::Pages;
use super::books::Books;
use super::entry::{Entry, Release, State};
use super::hands::{verdict, Note};
use crate::memory::phys::allocator::FreeReport;

impl<P> Books<P> {
    /// Remove the entry of `rel`, made `Freed` by the caller, and give its
    /// charge back; the entry, to be dropped with the lock let go, and the
    /// line the free calls for. Nothing changes for an entry that is not the
    /// one released.
    pub(crate) fn settle(
        &mut self,
        rel: &Release,
        report: FreeReport,
    ) -> (Option<Entry<P>>, Option<Note>) {
        let Some(place) = self.slots.get_mut(rel.slot.get()) else { return (None, None) };
        if place.as_ref().is_none_or(|e| e.serial != rel.serial || e.state != State::Freed) {
            return (None, None);
        }
        let Some(e) = place.take() else { return (None, None) };
        let (i, frames) = (e.class.index(), e.charged.map_or(0, Pages::get));
        if let Some(n) = self.class_entries.get_mut(i) {
            *n = n.saturating_sub(1);
        }
        if let Some(n) = self.class_frames.get_mut(i) {
            *n = n.saturating_sub(frames);
        }
        e.account.give_back(e.class, 1, frames);
        let note = rel.run.and_then(|(_, pages)| verdict(report, pages, e.imprint, &mut self.lost));
        if self.entries() == 0 {
            self.idle_due = true;
        }
        (Some(e), note)
    }

    /// Count the frames of a run no entry holds as lost; the frames lost
    /// since boot.
    pub(crate) fn lose(&mut self, pages: Pages) -> usize {
        self.lost = self.lost.saturating_add(pages.get());
        self.lost
    }

    /// Whether a `Live` entry names `pid`: at a pid handed out again none
    /// can, and one found is only told, never made `Dying` or freed.
    pub(crate) fn live_at(&self, pid: u32) -> bool {
        self.slots.iter().flatten().any(|e| e.pid == pid && e.state == State::Live)
    }

    /// The idle line, once the books are empty again and no entry was taken
    /// since (`admit`), at most once a second: the frames lost so far, or
    /// `None` when no line is due.
    pub(crate) fn idle(&mut self, now: u64) -> Option<usize> {
        if !self.idle_due || self.idle_second == Some(now) {
            return None;
        }
        self.idle_due = false;
        self.idle_second = Some(now);
        Some(self.lost)
    }
}
