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

/*
 * What the store may hold: every file lives in the heap of this capsule.
 *
 * A write grew its file with an infallible resize, and a copy cloned a file
 * whole, so any client that could write could ask for more than the heap
 * held, and the allocation failure aborted the store for every capsule on
 * the machine. The 2048 names were shared with no limit per client either,
 * so one client could leave nobody able to create a file.
 *
 * Now every byte a request adds is reserved fallibly and counted against
 * the budget of the machine (budget_size.rs), leaving the rest of the heap
 * to the server; past it, or when the heap refuses, the request is Full
 * (ENOSPC) and the store goes on. One owner creates at most a quarter of the names the store holds
 * (owner_share), never fewer than NAMES_PER_OWNER. The files of owner 0 (those
 * of the kernel, the seed, the packages staged from disk at boot) are held
 * to neither and not counted: clients share the whole budget beside them.
 */

use super::budget_size::names;
pub(super) use super::grow::{copy_of, grow, trim};
use super::types::{Store, MAX_FILES};

/// The least every machine gives client files together (budget_size.rs).
pub const DATA_BYTES_MAX: usize = 160 << 20;
/// The names one owner may hold on the smallest machine.
pub const NAMES_PER_OWNER: usize = owner_share(MAX_FILES);

/// The names one owner may hold of a store of `names`: a quarter, so no
/// client leaves the others without one.
pub const fn owner_share(names: usize) -> usize {
    names / 4
}

const KERNEL: u32 = 0;

impl Store {
    /// Bytes every client file but `except` holds allocated.
    pub fn held_except(&self, except: Option<usize>) -> usize {
        self.files
            .iter()
            .enumerate()
            .filter(|(i, f)| Some(*i) != except && f.owner != KERNEL)
            .fold(0usize, |sum, (_, f)| sum.saturating_add(f.data.capacity()))
    }

    /// How many names `owner` created.
    pub fn names_of(&self, owner: u32) -> usize {
        self.files.iter().filter(|f| f.owner == owner).count()
    }

    /// Whether `owner` may create `more` names.
    pub(super) fn may_name(&self, owner: u32, more: usize) -> bool {
        let share = owner_share(names()).max(NAMES_PER_OWNER);
        owner == KERNEL || self.names_of(owner).saturating_add(more) <= share
    }
}
