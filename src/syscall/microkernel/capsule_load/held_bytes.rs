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

//! The bytes each call that copies capsule artifacts holds (hold.rs), one
//! record per call: the thread that made it, the process it is part of, its
//! bytes, and a ticket no other record has had. A `Held` gives back the record of its ticket
//! alone. The teardown of a thread gives back every record it holds
//! (`forget`): a thread killed while its copy yields never drops its
//! `Held`, and the bytes would stay counted until the machine restarts.
//! No kernel types: kernel_proofs artifact_bounds runs it.

use spin::Mutex;

/// Calls holding bytes at once, across all threads.
pub(crate) const CALLS: usize = 256;

#[derive(Clone, Copy)]
struct Record {
    thread: u32,
    group: u32,
    bytes: usize,
    ticket: u64,
}

/// Every record held now, and the ticket of the next.
pub(crate) struct Ledger {
    at: [Option<Record>; CALLS],
    next: u64,
}

impl Ledger {
    pub(crate) const fn new() -> Self {
        Self { at: [None; CALLS], next: 1 }
    }

    /// The bytes held now, by every call.
    pub(crate) fn sum(&self) -> usize {
        self.at.iter().flatten().map(|r| r.bytes).sum()
    }

    /// The bytes the threads of process `group` hold now, all its calls.
    pub(crate) fn held_by_group(&self, group: u32) -> usize {
        self.at.iter().flatten().filter(|r| r.group == group).map(|r| r.bytes).sum()
    }

    /// The bytes `thread` holds now.
    #[cfg(test)]
    pub(crate) fn held_by(&self, thread: u32) -> usize {
        self.at.iter().flatten().filter(|r| r.thread == thread).map(|r| r.bytes).sum()
    }

    /// Give back every record `thread` holds, at its teardown.
    pub(crate) fn forget(&mut self, thread: u32) {
        for e in self.at.iter_mut() {
            if e.is_some_and(|r| r.thread == thread) {
                *e = None;
            }
        }
    }
}

/// The bytes of one call, given back on drop. A call of no bytes holds no
/// record.
#[must_use = "the reservation is released as soon as it is dropped"]
pub(crate) struct Held<'a> {
    ledger: &'a Mutex<Ledger>,
    ticket: Option<u64>,
}

impl Drop for Held<'_> {
    fn drop(&mut self) {
        let Some(ticket) = self.ticket else { return };
        for e in self.ledger.lock().at.iter_mut() {
            if e.is_some_and(|r| r.ticket == ticket) {
                *e = None;
            }
        }
    }
}

/// Hold `bytes` for `thread` of process `group`, unless it is no longer
/// `alive`, `admitted` refuses the bytes every call holds and those its
/// process holds, or every record is held; each is asked under the lock.
/// None is a refusal.
pub(crate) fn reserve(
    ledger: &Mutex<Ledger>,
    thread: u32,
    group: u32,
    alive: impl FnOnce() -> bool,
    bytes: usize,
    admitted: impl FnOnce(usize, usize) -> bool,
) -> Option<Held<'_>> {
    let mut held = ledger.lock();
    // A teardown gives back after the thread is a zombie: one before this
    // is seen here, one after finds the record taken here.
    if !alive() || !admitted(held.sum(), held.held_by_group(group)) {
        return None;
    }
    if bytes == 0 {
        return Some(Held { ledger, ticket: None });
    }
    let ticket = held.next;
    let free = held.at.iter_mut().find(|e| e.is_none())?;
    *free = Some(Record { thread, group, bytes, ticket });
    // One a call: 2^64 calls never pass, so no ticket comes twice.
    held.next = ticket.wrapping_add(1);
    Some(Held { ledger, ticket: Some(ticket) })
}
