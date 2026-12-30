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

//! `crate::keep`: the real keeper loop and snapshot, with the vfs write
//! answered by a disk of one record the tests read.

use std::cell::RefCell;

pub use crate::write_steps;

#[path = "../../capsule_policy/src/keep/snapshot.rs"]
mod snapshot;
#[path = "../../capsule_policy/src/keep/tick.rs"]
mod tick;

pub use tick::{now, tick, written_now};

thread_local! {
    static DISK: RefCell<Option<Vec<u8>>> = const { RefCell::new(None) };
}

/// The record on the disk, if one was ever written.
pub fn on_disk() -> Option<Vec<u8>> {
    DISK.with(|d| d.borrow().clone())
}

/// A disk that holds no record, so the next write is seen.
pub fn wipe_disk() {
    DISK.with(|d| *d.borrow_mut() = None);
}

mod attempt {
    /// The write of the capsule, kept at once.
    pub(super) fn once() -> bool {
        super::DISK.with(|d| *d.borrow_mut() = Some(super::snapshot::record()));
        true
    }
}
