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

//! Every copy of a capsule artifact a call holds, kept here and not only
//! on the stack of its thread (copied.rs). A thread killed while its copy
//! yields never returns to the call, so a buffer only its stack knows was
//! never freed: the image and every record copied before it stayed taken
//! until the machine restarted. Its teardown removes every slot of the
//! thread here instead (`forget_one`). No kernel types: kernel_proofs
//! artifact_bounds runs it.

use alloc::vec::Vec;

/// Copies held at once, across all threads: five for each call the bytes
/// ledger can hold (held_bytes.rs), so calls within its bounds never find
/// the shelf full, but for the copies some forms make before their hold,
/// which never yield.
pub(crate) const SLOTS: usize = 5 * super::held_bytes::CALLS;

struct Slot {
    thread: u32,
    ticket: u64,
    // None while the call has the bytes out to add a piece.
    bytes: Option<Vec<u8>>,
}

/// Every copy kept now, and the ticket of the next.
pub(crate) struct Shelf {
    at: Vec<Option<Slot>>,
    next: u64,
}

impl Shelf {
    pub(crate) fn new() -> Self {
        Self { at: (0..SLOTS).map(|_| None).collect(), next: 1 }
    }

    /// Keep `bytes` for `thread` under a ticket no slot has had, unless the
    /// thread is no longer `alive`, asked under the lock, or every slot is
    /// taken: the bytes come back then, to be dropped outside the lock.
    pub(crate) fn keep(
        &mut self,
        thread: u32,
        alive: impl FnOnce() -> bool,
        bytes: Vec<u8>,
    ) -> Result<u64, Vec<u8>> {
        // A teardown forgets after the thread is a zombie: one before this
        // is seen here, one after finds the slot taken here.
        if !alive() {
            return Err(bytes);
        }
        let ticket = self.next;
        let Some(free) = self.at.iter_mut().find(|s| s.is_none()) else { return Err(bytes) };
        *free = Some(Slot { thread, ticket, bytes: Some(bytes) });
        // One a copy: 2^64 copies never pass, so no ticket comes twice.
        self.next = ticket.wrapping_add(1);
        Ok(ticket)
    }

    /// The bytes of `ticket`, lent to its call to add a piece with no yield
    /// between: the slot stays, so a teardown meanwhile still removes it.
    pub(crate) fn lend(&mut self, ticket: u64) -> Option<Vec<u8>> {
        self.slot(ticket)?.bytes.take()
    }

    /// Lent bytes put back. Refused, the bytes back, when the slot is gone:
    /// the thread was torn down meanwhile, and its call ends.
    pub(crate) fn put_back(&mut self, ticket: u64, bytes: Vec<u8>) -> Result<(), Vec<u8>> {
        match self.slot(ticket) {
            Some(slot) if slot.bytes.is_none() => {
                slot.bytes = Some(bytes);
                Ok(())
            }
            _ => Err(bytes),
        }
    }

    /// The slot of `ticket` removed, with its bytes; None when it is gone
    /// or its bytes are out.
    pub(crate) fn close(&mut self, ticket: u64) -> Option<Vec<u8>> {
        let at = self.at.iter_mut().find(|s| s.as_ref().is_some_and(|s| s.ticket == ticket))?;
        at.take()?.bytes
    }

    /// One slot of `thread` removed, at its teardown: its bytes, empty if
    /// they were out, or None when the thread holds no slot.
    pub(crate) fn forget_one(&mut self, thread: u32) -> Option<Vec<u8>> {
        let at = self.at.iter_mut().find(|s| s.as_ref().is_some_and(|s| s.thread == thread))?;
        Some(at.take()?.bytes.unwrap_or_default())
    }

    /// The bytes `thread` keeps now, in slots whose bytes are in.
    #[cfg(test)]
    pub(crate) fn held_by(&self, thread: u32) -> usize {
        let mine = self.at.iter().flatten().filter(|s| s.thread == thread);
        mine.filter_map(|s| s.bytes.as_ref()).map(Vec::len).sum()
    }

    fn slot(&mut self, ticket: u64) -> Option<&mut Slot> {
        self.at.iter_mut().flatten().find(|s| s.ticket == ticket)
    }
}
