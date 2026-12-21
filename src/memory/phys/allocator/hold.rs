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

//! The lock of the allocator as a work in steps takes it: one step per hold,
//! the lock let go between two. The kernel holds it through `locked` with
//! interrupts off (stretched.rs); a host proof holds a state of its own.

use super::super::types::AllocatorState;

pub(crate) trait Hold {
    /// `f` on the state, in one hold of the lock.
    fn hold<R>(&mut self, f: impl FnOnce(&mut AllocatorState) -> R) -> R;
    /// `hold`, with the count of frames promised to loads and not yet taken
    /// (promised.rs) beside the state.
    fn hold_counted<R>(&mut self, f: impl FnOnce(&mut AllocatorState, &mut usize) -> R) -> R;
    /// After hold number `stretch` of a search, with the lock let go.
    fn between(&mut self, stretch: u32);
}
