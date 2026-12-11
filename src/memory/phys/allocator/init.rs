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

//! `init_with_bitmap`: takes a physical range under management with every
//! frame free and its bitmap at a caller-given buffer, refusing a second
//! init, an empty range or a bitmap too small.

use super::super::constants::{
    align_down, align_up, bitmap_bytes_for_frames, frames_in_range, PAGE_SIZE_U64,
};
use super::super::error::{PhysAllocError, PhysAllocResult};
use super::super::types::AllocatorState;
use super::random::derive_seed;
use crate::memory::addr::PhysAddr;

/// Take `[managed_start, managed_end)` under management, every frame free,
/// with its bitmap at `bitmap_ptr`.
///
/// # Safety
///
/// `bitmap_ptr` is valid for reads and writes of `bitmap_bytes` bytes for
/// the rest of the life of the kernel, and nothing but this allocator reads or
/// writes them from now on. The bytes needed are checked against
/// `bitmap_bytes` below; the pointer cannot be.
pub unsafe fn init_with_bitmap(
    state: &mut AllocatorState,
    managed_start: PhysAddr,
    managed_end: PhysAddr,
    bitmap_ptr: *mut u8,
    bitmap_bytes: usize,
) -> PhysAllocResult<()> {
    // A second init would forget every frame handed out under the first.
    if state.is_initialized() {
        return Err(PhysAllocError::AlreadyInitialized);
    }
    if managed_end.as_u64() <= managed_start.as_u64() {
        return Err(PhysAllocError::InvalidRange);
    }
    let aligned_start = align_up(managed_start.as_u64(), PAGE_SIZE_U64);
    let aligned_end = align_down(managed_end.as_u64(), PAGE_SIZE_U64);
    if aligned_end <= aligned_start {
        return Err(PhysAllocError::NoCompletePagesInRange);
    }
    let frame_count = frames_in_range(aligned_start, aligned_end);
    let required_bytes = bitmap_bytes_for_frames(frame_count);
    if bitmap_bytes < required_bytes {
        return Err(PhysAllocError::BitmapTooSmall);
    }
    if bitmap_ptr.is_null() {
        return Err(PhysAllocError::InvalidBitmapPointer);
    }
    state.frame_start = aligned_start;
    state.frame_count = frame_count;
    /* Every frame is RAM until the holes of the boot map are taken out. */
    state.usable_frames = frame_count;
    state.bitmap_ptr = bitmap_ptr;
    state.bitmap_bytes = bitmap_bytes;
    state.next_hint = 0;
    state.random_seed = derive_seed();
    if let Some(mut bits) = state.bits() {
        bits.zero();
    }
    Ok(())
}
