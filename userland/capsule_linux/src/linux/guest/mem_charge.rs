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

//! The pages a span adds, taken from the box's memory ceiling before they are
//! mapped and given back when they are not (boxed/memory.rs).

use super::handle::Guest;
use super::held::{backed_in, to_back};

impl Guest {
    /// What backing all of `[at, at + len)` adds to what the guest holds,
    /// taken from its box's ceiling: None when that would pass it.
    pub(super) fn take_span(&self, at: u64, len: u64) -> Option<u64> {
        let add = to_back(&self.regions, at, len);
        crate::linux::boxed::take_pages(add).then_some(add)
    }

    /// What the guest holds backed inside `[at, at + len)`, before it goes.
    pub(super) fn held_in(&self, at: u64, len: u64) -> u64 {
        backed_in(&self.regions, at, len)
    }
}
