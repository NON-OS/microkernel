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

//! The steps of a call on its own `Live` entry (ADR 0004, checks page, steps
//! 5 to 7, and 13): the records moved in, the rate, the search gate of its
//! class, and what `finish` takes back. The charge of step 8 is in
//! `books_claim.rs`. Each changes nothing for a ticket whose entry is gone or
//! no longer `Live`.

use alloc::vec::Vec;

use super::super::bounds::{ARGS_MAX, RECORD_MAX, TRAILER_MAX};
use super::super::stage_bounds::Pages;
use super::books::Books;
use super::entry::{Entry, Imprint, State, Ticket};

/// Record buffers of one entry: certificate, manifest, trailer, arguments.
pub(crate) const RECORDS_MAX: usize = 4;
/// The record buffers of an entry, in place: a buffer is moved in under the
/// lock and nothing is allocated there.
pub(crate) type Records = [Option<Vec<u8>>; RECORDS_MAX];
/// Heap bytes of the records of one entry, each record at its bound.
pub(crate) const RECORDS_BYTES_MAX: usize = 2 * RECORD_MAX + TRAILER_MAX + ARGS_MAX;

pub(super) fn live<'a, P>(books: &'a mut Books<P>, t: &Ticket) -> Option<&'a mut Entry<P>> {
    books.entry_of(t).filter(|e| e.state == State::Live)
}

impl<P> Books<P> {
    /// Move a record buffer into the entry; the buffer back, to be dropped
    /// with the lock let go, past `RECORDS_MAX` buffers or `RECORDS_BYTES_MAX`
    /// bytes.
    pub(crate) fn keep_record(&mut self, t: &Ticket, record: Vec<u8>) -> Result<(), Vec<u8>> {
        let Some(e) = live(self, t) else { return Err(record) };
        let bytes = e.record_bytes.checked_add(record.len()).filter(|&b| b <= RECORDS_BYTES_MAX);
        match (bytes, e.records.iter_mut().find(|r| r.is_none())) {
            (Some(b), Some(place)) => {
                e.record_bytes = b;
                *place = Some(record);
                Ok(())
            }
            _ => Err(record),
        }
    }

    /// Count one stage in the rate of the account and class, in second `now`.
    pub(crate) fn pace(&mut self, t: &Ticket, now: u64) -> bool {
        live(self, t).is_some_and(|e| e.account.pace(e.class, now))
    }

    /// Take the search gate of the class of the entry, or find it held by
    /// another entry.
    pub(crate) fn enter_gate(&mut self, t: &Ticket) -> bool {
        let Some(i) = live(self, t).map(|e| e.class.index()) else { return false };
        match self.gate.get_mut(i) {
            Some(g) if g.is_none_or(|s| s == t.serial) => {
                *g = Some(t.serial);
                true
            }
            _ => false,
        }
    }

    /// Let go of every gate the entry of `serial` holds.
    pub(crate) fn leave_gate(&mut self, serial: u64) {
        self.gate.iter_mut().filter(|g| **g == Some(serial)).for_each(|g| *g = None);
    }

    /// What `finish` takes back before it zeroes: the records and the gate.
    pub(crate) fn unload(&mut self, t: &Ticket) -> Records {
        self.leave_gate(t.serial);
        live(self, t).map(|e| core::mem::take(&mut e.records)).unwrap_or_default()
    }

    /// Move the promise of the run into the entry; the promise back, to be
    /// dropped with the lock let go, when the entry is not `Live`.
    pub(crate) fn keep_promise(&mut self, t: &Ticket, promise: P) -> Option<P> {
        match live(self, t) {
            Some(e) => e.promise.replace(promise),
            None => Some(promise),
        }
    }

    /// The frames of the image of a `Live` entry, read once at the take.
    pub(crate) fn pages_of(&mut self, t: &Ticket) -> Option<Pages> {
        live(self, t).map(|e| e.pages)
    }

    /// The run of a `Live` entry: its first byte and its frames.
    pub(crate) fn run_of(&mut self, t: &Ticket) -> Option<(u64, Pages)> {
        live(self, t).and_then(|e| e.run.zip(e.charged))
    }

    /// Name the child and the measurement a quarantine line of the run reports.
    pub(crate) fn imprint(&mut self, t: &Ticket, imprint: Imprint) {
        if let Some(e) = live(self, t) {
            e.imprint = imprint;
        }
    }
}
