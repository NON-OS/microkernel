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

//! The stage books: a fixed table of `STAGE_ENTRIES` entries under one lock
//! (ADR 0004, teardown page). A call takes an entry before it copies
//! anything, and every resource it takes after that is in the entry. The
//! steps of the drain are in `books_work.rs`, those of a call in
//! `books_run.rs` and `books_claim.rs`.

use alloc::sync::Arc;

use super::super::stage_bounds::{Class, Pages, STAGE_ENTRIES};
use super::account::StageAccount;
use super::entry::{Entry, GivenUp, State, Ticket, Worker};
use super::work::Slot;

pub(crate) struct Books<P> {
    pub(crate) slots: [Option<Entry<P>>; STAGE_ENTRIES],
    /// Entries and frames of each class, every state together.
    pub(crate) class_entries: [usize; 3],
    pub(crate) class_frames: [usize; 3],
    pub(crate) next_serial: u64,
    /// The serial of the entry that holds the search gate of each class.
    pub(crate) gate: [Option<u64>; 3],
    /// Frames whose free was refused since boot (`STAGE_LOST`).
    pub(crate) lost: usize,
    /// The books emptied since the last idle line, and the second of that line.
    pub(crate) idle_due: bool,
    pub(crate) idle_second: Option<u64>,
}

/// A take refused: the class or the account holds all its entries (ENOMEM).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct NoRoom;

impl<P> Books<P> {
    pub(crate) const fn new() -> Self {
        Books {
            slots: [const { None }; STAGE_ENTRIES],
            class_entries: [0; 3],
            class_frames: [0; 3],
            next_serial: 1,
            gate: [None; 3],
            lost: 0,
            idle_due: false,
            idle_second: None,
        }
    }

    /// Entries held, every state together.
    pub(crate) fn entries(&self) -> usize {
        self.slots.iter().filter(|s| s.is_some()).count()
    }

    /// The entry of `t`, while it is the one the ticket was given for.
    pub(super) fn entry_of(&mut self, t: &Ticket) -> Option<&mut Entry<P>> {
        let e = self.slots.get_mut(t.slot.get())?.as_mut()?;
        (e.serial == t.serial && e.pid == t.pid).then_some(e)
    }

    /// Make the `Live` entry of `pid` `Dying`: `orphan` once its thread is
    /// gone, or the stale check of step 4, where such an entry was left by a
    /// handler without `finish`. Its records and its promise are handed back
    /// to be dropped with the lock let go, and the gate it held is let go.
    /// A call that owned it is gone for good, killed in the yields of its
    /// claim, so its ownership ends here and the drain can take the entry.
    pub(crate) fn make_dying(&mut self, pid: u32) -> Option<GivenUp<P>> {
        let e = self.slots.iter_mut().flatten().find(|e| e.pid == pid && e.state == State::Live)?;
        e.state = State::Dying;
        if e.owner == Some(Worker::Call(pid)) {
            e.owner = None;
        }
        let serial = e.serial;
        let given = (core::mem::take(&mut e.records), e.promise.take());
        self.leave_gate(serial);
        Some(given)
    }

    /// An entry for a call of `pid` of `class` staging `pages` frames,
    /// charged to `account`, or the count with no room left.
    pub(crate) fn admit(
        &mut self,
        pid: u32,
        account: &Arc<StageAccount>,
        (class, pages): (Class, Pages),
    ) -> Result<Ticket, NoRoom> {
        let (books_max, account_max) = class.entries();
        let count = self.class_entries.get_mut(class.index()).ok_or(NoRoom)?;
        let new_count = count.checked_add(1).filter(|&n| n <= books_max).ok_or(NoRoom)?;
        let serial = self.next_serial;
        let next = serial.checked_add(1).ok_or(NoRoom)?;
        let free = self.slots.iter_mut().enumerate().find(|(_, s)| s.is_none());
        let (i, place) = free.ok_or(NoRoom)?;
        let slot = Slot::of(i).ok_or(NoRoom)?;
        if !account.add_entry(class, account_max) {
            return Err(NoRoom);
        }
        *count = new_count;
        self.next_serial = next;
        self.idle_due = false;
        *place = Some(Entry::live(serial, pid, Arc::clone(account), (class, pages)));
        Ok(Ticket { slot, serial, pid })
    }
}
