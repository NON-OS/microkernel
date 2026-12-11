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

//! The few records the boot asks about before the desktop is up, walked
//! first and handed over as soon as they verify.
//!
//! The store is adopted whole once every entry has been read and its digest
//! checked, and on an image with a Linux tree that is hundreds of entries.
//! The policy store cannot say whether the machine keeps state, or put back
//! what Settings kept, until it has read the records of the setup, so every one of
//! those answers waited on the last font of the tree. These records lead the
//! walk instead, and once they are all through the reader is told they are
//! all there is of them.
//!
//! A load that fails or is given up on after that keeps them: each passed
//! its own digest, as every entry adopted at the end does. A later attempt
//! walks them again, and adoption skips a name already held. The store as a
//! whole is still not settled until a load finishes or is given up on, so a
//! reader of `settled` never takes the early records for the whole store.

use alloc::vec::Vec;

use super::super::store::StoreEntry;
use super::super::store_toc::TocEntry;
use super::types::Load;

/// Where those records live: what setup chose, what Settings kept since, and
/// the lock.
pub const EARLY: [&str; 3] = ["/nonos/setup/", "/nonos/settings/", "/nonos/lock/"];

/// Whether `name` is one of those records.
pub fn is_early(name: &str) -> bool {
    EARLY.iter().any(|prefix| name.starts_with(prefix))
}

/// Move the early records to the head of the walk, the rest staying in table
/// order behind them, and say how many lead.
pub(super) fn early_first(toc: &mut [TocEntry]) -> usize {
    toc.sort_by_key(|entry| !is_early(&entry.name));
    toc.iter().take_while(|entry| is_early(&entry.name)).count()
}

impl Load {
    /// The entries staged so far, once every early record has been walked:
    /// each that verified is among them, each damaged one counted. Given
    /// once, and at once when the table holds none.
    pub fn take_early(&mut self) -> Option<Vec<StoreEntry>> {
        if self.early_given || self.idx < self.early {
            return None;
        }
        self.early_given = true;
        Some(core::mem::take(&mut self.staged))
    }
}
