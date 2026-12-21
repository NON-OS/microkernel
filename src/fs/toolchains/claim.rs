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

//! The claim on the chunk hashes of a bundle (book.rs) as the kernel takes
//! and gives it back. A claim names the thread that reads, so the claim of
//! a thread killed during its read is never held for the boot: its death
//! gives it back (process/exit/forget.rs), and a caller that finds the
//! claimant gone takes it over. Liveness is asked with the shelf unlocked,
//! so the shelf lock never waits on the process table.

use spin::Mutex;

use super::book::Look;
use super::serve::{Hashes, SHELF};
use super::shelf::Shelf;
use crate::process::core::PROCESS_TABLE;

/// The claim of thread `caller` on the hashes of bundle `i`, as the book
/// answers it: Unread when `caller` now holds it and is to read them.
pub(super) fn claim(shelf: &Mutex<Shelf<Hashes>>, i: usize, caller: u32) -> Look<Hashes> {
    let seen = shelf.lock().claim_hashes(i, caller, None);
    match seen {
        Look::Reading(p) if PROCESS_TABLE.find_by_pid(p).is_none() => {
            shelf.lock().claim_hashes(i, caller, Some(p))
        }
        seen => seen,
    }
}

/// The claim of `caller` given back after a failed read, and its error.
pub(super) fn release(shelf: &Mutex<Shelf<Hashes>>, i: usize, caller: u32, e: i64) -> i64 {
    shelf.lock().release_hashes(i, caller);
    e
}

/// Thread `pid` died: every claim it held is given back.
pub(crate) fn forget_claims(pid: u32) {
    if let Some(shelf) = SHELF.get() {
        shelf.lock().forget(pid);
    }
}
