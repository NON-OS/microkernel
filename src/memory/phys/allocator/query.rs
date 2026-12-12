// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! Physical allocator queries: zone statistics, the managed range, usable
//! memory in bytes, and the largest free run.

use super::super::bitmap;
use super::super::constants::PAGE_SIZE_U64;
use super::super::types::{AllocatorState, ZoneStats};

/// The usable frames and the free count: one load each, under the lock.
pub fn get_zone_stats(state: &mut AllocatorState) -> ZoneStats {
    if !state.is_initialized() {
        return ZoneStats::new(0, 0);
    }
    ZoneStats::new(state.usable_frames, state.free_frames())
}

pub fn managed_range(state: &AllocatorState) -> (u64, u64) {
    let start = state.frame_start;
    let size = (state.frame_count as u64).saturating_mul(PAGE_SIZE_U64);
    let end = start.saturating_add(size);
    (start, end)
}

/* Bytes of usable RAM, which is not the span: holes in it are no memory. */
pub fn total_memory(state: &AllocatorState) -> u64 {
    (state.usable_frames as u64).saturating_mul(PAGE_SIZE_U64)
}

pub fn largest_free_run(state: &mut AllocatorState) -> usize {
    state.bits().map_or(0, |bits| bitmap::largest_free_run(&bits))
}
