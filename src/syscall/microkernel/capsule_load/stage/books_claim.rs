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

//! Step 8 on the books (ADR 0004, checks page): the frames of the run charged
//! to the share of the class and to the account in one hold, the run claimed
//! after with the lock let go, then recorded in the entry, or the charge
//! given back. The call owns its entry from the charge to the record, so no
//! drain frees it while the call runs. The search of the claim yields; a
//! thread killed there never returns, and `make_dying` ends its ownership so
//! the drain gives the entry and its charge back.

use super::super::stage_bounds::{account_frames, share, stage_group, Pages};
use super::books::Books;
use super::entry::{Ticket, Worker};

impl<P> Books<P> {
    /// Charge the frames of the image to the class and the account of the
    /// entry, each within its share, `usable` the frames of RAM, and own the
    /// entry until `attach` or `uncharge`: one run per entry, and only while
    /// the entry holds the promise the run is claimed from, which only a
    /// `Live` entry does (`make_dying`, `keep_promise`). The frames charged.
    pub(crate) fn charge(&mut self, t: &Ticket, usable: usize) -> Option<Pages> {
        let e = self.slots.get_mut(t.slot.get()).and_then(Option::as_mut)?;
        let fresh = e.charged.is_none() && e.promise.is_some() && e.owner.is_none();
        if e.serial != t.serial || e.pid != t.pid || !fresh {
            return None;
        }
        let (class, i, pages) = (e.class, e.class.index(), e.pages);
        let class_frames = self.class_frames.get_mut(i)?;
        let sum = class_frames.checked_add(pages.get()).filter(|&s| s <= share(class, usable))?;
        let max = (account_frames(class, usable), stage_group(usable));
        if !e.account.add_frames(class, pages.get(), max) {
            return None;
        }
        *class_frames = sum;
        e.charged = Some(pages);
        e.owner = Some(Worker::Call(t.pid));
        Some(pages)
    }

    /// Give back the charge of an entry whose promise or claim was refused,
    /// in any state, and its promise, to be dropped with the lock let go.
    pub(crate) fn uncharge(&mut self, t: &Ticket) -> Option<P> {
        let e = self.entry_of(t).filter(|e| e.run.is_none())?;
        let promise = e.promise.take();
        if e.owner == Some(Worker::Call(t.pid)) {
            e.owner = None;
        }
        if let Some(pages) = e.charged.take() {
            e.account.give_back(e.class, 0, pages.get());
            let i = e.class.index();
            if let Some(n) = self.class_frames.get_mut(i) {
                *n = n.saturating_sub(pages.get());
            }
        }
        promise
    }

    /// Record the run claimed for the entry the call owns, and hand the
    /// promise back to be dropped with the lock let go: whether the entry is
    /// still `Live`. `None` for an entry the call does not own, which is one
    /// made `Dying`: its call was killed in the search and never asks.
    pub(crate) fn attach(&mut self, t: &Ticket, start: u64) -> Option<(bool, Option<P>)> {
        let owner = Some(Worker::Call(t.pid));
        let e = self.entry_of(t).filter(|e| e.owner == owner && e.run.is_none())?;
        e.run = Some(start);
        e.owner = None;
        Some((e.state == super::entry::State::Live, e.promise.take()))
    }

    /// Hand a run claimed for an entry the call no longer owns, one made
    /// `Dying` meanwhile, to the drain: recorded in it, then zeroed and freed
    /// as any dying run. False when the entry is gone or holds a run, which
    /// needs the call to outlive its orphan, as finalize never lets it.
    pub(crate) fn adopt(&mut self, t: &Ticket, start: u64) -> bool {
        let Some(e) = self.entry_of(t) else { return false };
        let free = e.state == super::entry::State::Dying && e.owner.is_none() && e.run.is_none();
        if free {
            e.run = Some(start);
        }
        free
    }
}
