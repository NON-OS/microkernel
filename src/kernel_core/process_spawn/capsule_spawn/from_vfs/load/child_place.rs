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

//! One place held for a child (child_pending.rs). A spawn counts the live
//! children of its parent and the places already held for it, and holds
//! one more, under one lock, so two threads of one parent can not both
//! pass the bound on the same count; the place is given back when the
//! `Hold` is dropped, after the install, or by the teardown of its thread,
//! and the install asks it again (child_kept.rs).
//! No kernel dependency: kernel_proofs spawn_bounds runs it with threads.

use spin::Mutex;

use super::child_pending::Pending;

/// Who asks for a place: the parent it counts against, and the thread
/// that holds it, whose teardown gives it back.
#[derive(Clone, Copy)]
pub(crate) struct Asker {
    pub(crate) parent: u32,
    pub(crate) thread: u32,
}

/// Why no place is held.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Refused {
    /// The bound refused the live children and places held, this sum.
    Bound(usize),
    /// Every place of the table is held.
    Full,
    /// The thread is torn down already: its teardown gave back its places
    /// and finds none taken later.
    Ended,
}

/// One place held for a child of `parent`, given back on drop.
pub(crate) struct Hold<'a> {
    pub(super) table: &'a Mutex<Pending>,
    pub(super) ticket: u64,
    #[cfg(any(test, feature = "nonos-dev-attest"))]
    parent: u32,
}

// Asked again by the tool form alone, on a development kernel.
#[cfg(any(test, feature = "nonos-dev-attest"))]
impl Hold<'_> {
    /// The parent the place is held for.
    pub(crate) fn parent(&self) -> u32 {
        self.parent
    }
}

impl Drop for Hold<'_> {
    fn drop(&mut self) {
        self.table.lock().give(self.ticket);
    }
}

/// Hold one more place for `who` unless its thread is no longer `alive`,
/// `refused` answers yes on the live children and the places held for the
/// parent, or the table is full; each is asked under the lock.
pub(crate) fn reserve(
    table: &Mutex<Pending>,
    who: Asker,
    alive: impl FnOnce() -> bool,
    live: impl FnOnce() -> usize,
    refused: impl FnOnce(usize) -> bool,
) -> Result<Hold<'_>, Refused> {
    let mut held = table.lock();
    // A teardown gives back after the thread is a zombie: one before this
    // is seen here, one after finds the place taken here.
    if !alive() {
        return Err(Refused::Ended);
    }
    let sum = live() + held.count(who.parent);
    if refused(sum) {
        return Err(Refused::Bound(sum));
    }
    let ticket = held.take(who.parent, who.thread).ok_or(Refused::Full)?;
    Ok(Hold {
        table,
        ticket,
        #[cfg(any(test, feature = "nonos-dev-attest"))]
        parent: who.parent,
    })
}

/// Whether the bound still admits the child of `hold`, asked again: the
/// live children and the places held for others than this one. A place
/// the teardown of its thread gave back admits nothing.
#[cfg(any(test, feature = "nonos-dev-attest"))]
pub(crate) fn still(
    hold: &Hold<'_>,
    live: impl FnOnce() -> usize,
    refused: impl FnOnce(usize) -> bool,
) -> bool {
    let held = hold.table.lock();
    if !held.holds(hold.ticket) {
        return false;
    }
    let others = held.count(hold.parent).saturating_sub(1);
    !refused(live() + others)
}
