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

//! The place of a child asked again by its install (runner/install), once
//! the child is in the process table and before it can run. With several
//! CPUs a killed thread runs on to its next yield, and its teardown gives
//! its place back meanwhile: a spawn of the same parent then counts neither
//! the place nor a child not yet created, and both children would start,
//! one past the bound. Asked under the lock of the table, after the child
//! is created: a teardown before the ask is seen, and the child is torn
//! down unrun; every reserve after the ask counts the child as live. No new
//! lock order: the process table is not held when this is asked. No kernel
//! dependency: kernel_proofs spawn_bounds runs it with threads.

use spin::Mutex;

use super::child_pending::Pending;
use super::child_place::Hold;

/// The place a `Hold` keeps, as the install of its child asks it again.
/// Copy, so an attested parent carries it to the install; a `Placed` that
/// outlives its `Hold` is kept no longer.
#[derive(Clone, Copy)]
pub(crate) struct Placed<'a> {
    table: &'a Mutex<Pending>,
    ticket: u64,
}

impl<'a> Hold<'a> {
    /// The place this `Hold` keeps.
    pub(crate) fn placed(&self) -> Placed<'a> {
        Placed { table: self.table, ticket: self.ticket }
    }
}

impl Placed<'_> {
    /// Whether the place is held still: not given back by the teardown of
    /// the thread that holds it, nor by its drop.
    pub(crate) fn kept(self) -> bool {
        self.table.lock().holds(self.ticket)
    }
}
