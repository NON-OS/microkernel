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

//! What the caches of the City may take of its heap: what the heap has free,
//! less a quarter of the heap, kept for the buffers of each frame and for
//! the blocks a heap that has held others can no longer give in one run. A cache that would not
//! fit is not kept, and the frame is drawn the uncached way, the same
//! picture: the City runs out of nothing it could do without.

use nonos_libc::heap_stats;

/// The share of the heap kept free whatever the caches hold: a quarter.
const RESERVE_SHARE: usize = 4;

/// The bytes a cache may take now.
pub fn room() -> Option<usize> {
    let s = heap_stats();
    Some(s.size.saturating_sub(s.used).saturating_sub(s.size / RESERVE_SHARE))
}
