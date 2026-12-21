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

//! `Copied`: one copy of a capsule artifact, kept on the shelf (shelf.rs)
//! from its first byte until its call takes it, past its last yield. The
//! call adds each piece to the bytes with no yield while they are out, so
//! at every yield all its copies are on the shelf, and the teardown of a
//! thread killed there frees them (`forget`).
//!
//! Lock order: `SHELF`, then the read lock of the process table, then the
//! state of a process (`alive`). `forget` takes `SHELF` alone, and no bytes
//! are dropped under it. The bytes are only ever moved between the shelf
//! and the call, never shared, so the teardown frees nothing the call still
//! reads: bytes out when it runs come back to the call refused. A free in
//! the teardown costs what the drop at the end of the call would have.

use alloc::vec::Vec;
use spin::Mutex;

use super::shelf::Shelf;
use crate::syscall::microkernel::errnos::{ERRNO_NOMEM, ERRNO_SRCH};

// Made at the first copy, on the heap: 1 280 slots are past what a static
// table should hold. A teardown before any copy finds nothing to free.
static SHELF: spin::Once<Mutex<Shelf>> = spin::Once::new();

fn shelf() -> &'static Mutex<Shelf> {
    SHELF.call_once(|| Mutex::new(Shelf::new()))
}

/// A copy on the shelf, removed and freed on drop.
#[must_use = "the copy is freed as soon as it is dropped"]
pub(crate) struct Copied {
    // None for an artifact of no bytes, which holds no slot.
    ticket: Option<u64>,
}

impl Copied {
    /// An artifact the request leaves empty.
    pub(crate) const fn empty() -> Self {
        Self { ticket: None }
    }

    /// Keep `bytes` for the calling thread: ENOMEM when every slot is taken
    /// or the thread is torn down already, the bytes freed.
    pub(crate) fn keep(bytes: Vec<u8>) -> Result<Self, i64> {
        let thread = crate::process::current_pid().unwrap_or(0);
        let alive = || thread == 0 || crate::process::exit::alive(thread);
        let kept = shelf().lock().keep(thread, alive, bytes);
        kept.map(|ticket| Self { ticket: Some(ticket) }).map_err(|_| ERRNO_NOMEM)
    }

    /// The bytes out to add a piece; ESRCH when the teardown took them.
    pub(super) fn lend(&self) -> Result<Vec<u8>, i64> {
        let ticket = self.ticket.ok_or(ERRNO_SRCH)?;
        shelf().lock().lend(ticket).ok_or(ERRNO_SRCH)
    }

    /// The bytes back on the shelf, before the call next yields; ESRCH,
    /// the bytes freed, when the teardown removed the slot meanwhile.
    pub(super) fn put_back(&self, bytes: Vec<u8>) -> Result<(), i64> {
        let ticket = self.ticket.ok_or(ERRNO_SRCH)?;
        let refused = shelf().lock().put_back(ticket, bytes);
        refused.map_err(|_| ERRNO_SRCH)
    }

    /// Whether the bytes meet `ok`, read in place with no yield, so a call
    /// refuses them where it copied them and keeps them on the shelf.
    pub(crate) fn holds(&self, ok: impl FnOnce(&[u8]) -> bool) -> Result<bool, i64> {
        if self.ticket.is_none() {
            return Ok(ok(&[]));
        }
        let bytes = self.lend()?;
        let answer = ok(&bytes);
        self.put_back(bytes)?;
        Ok(answer)
    }

    /// The bytes, off the shelf. Taken only once the call yields no more:
    /// from here on only its stack holds them.
    pub(crate) fn take(mut self) -> Result<Vec<u8>, i64> {
        let Some(ticket) = self.ticket.take() else { return Ok(Vec::new()) };
        let bytes = shelf().lock().close(ticket);
        bytes.ok_or(ERRNO_SRCH)
    }
}

impl Drop for Copied {
    fn drop(&mut self) {
        let Some(ticket) = self.ticket else { return };
        let bytes = shelf().lock().close(ticket);
        drop(bytes);
    }
}

/// Free every copy the thread `pid` keeps: its teardown, once it is a
/// zombie (process/exit/forget.rs). The teardown may run with interrupts
/// masked, so the wait answers TLB shootdowns.
pub(crate) fn forget(pid: u32) {
    let Some(shelf) = SHELF.get() else { return };
    loop {
        let bytes = crate::smp::lock_responsive(shelf).forget_one(pid);
        let Some(bytes) = bytes else { return };
        drop(bytes);
    }
}
