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

//! A heap grown by hand after it was bound: one fresh piece mapped and added,
//! as an extension of the last region when it begins where that one ends and
//! as a region of its own otherwise, with the cap raised by as much. A
//! capsule that serves can bind the heap its first requests need and grow
//! toward the rest between requests (vfs: track 8b); every heap also grows
//! by itself when a block finds no room (growth.rs).

use super::allocator::ALLOCATOR;
use super::error::HeapError;
use super::init::bound_yet;

/// Grow the heap by `bytes`, at most `span::PIECE`. `MmapFailed` when there
/// is no memory for it; `NotContiguous` when it met no region and the region
/// table is full (the piece is given back); `NotInitialized` before the heap
/// is bound.
pub fn grow(bytes: usize) -> Result<(), HeapError> {
    if !bound_yet() {
        return Err(HeapError::NotInitialized);
    }
    if bytes == 0 || bytes > super::span::PIECE {
        return Err(HeapError::MmapFailed);
    }
    super::growth::by_hand(ALLOCATOR.regions(), bytes)
}
