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

//! The allocator first and only init from the heap.

extern crate alloc;

use super::super::constants::{bitmap_bytes_for_frames, BITS_PER_BYTE, PAGE_SIZE};
use super::super::error::{PhysAllocError, PhysAllocResult};
use super::api::locked;
use super::reserve::keep_usable_in;
use super::{init_with_bitmap, reserve_range};
use crate::memory::addr::PhysAddr;

/// Take `[managed_start, managed_end)` under management, with a bitmap
/// from the heap. Refused once the allocator is running, and when the
/// the frames of bitmap cannot be found; those frames and the kernel
/// image are reserved before anything is allocated (own_frames.rs).
pub fn phys_init(managed_start: PhysAddr, managed_end: PhysAddr) -> PhysAllocResult<()> {
    phys_init_keeping(managed_start, managed_end, None)
}

/// phys_init, and with `usable` (the usable regions of the firmware map, sorted)
/// every frame of the span none covers reserved too, in the same hold of
/// the lock: interrupts are on by now, and nothing may allocate a frame of
/// a hole or of the memory of the loader between init and that reservation.
pub fn phys_init_keeping(
    managed_start: PhysAddr,
    managed_end: PhysAddr,
    usable: Option<&[(u64, u64)]>,
) -> PhysAllocResult<()> {
    if locked(|s| s.is_initialized()) {
        return Err(PhysAllocError::AlreadyInitialized);
    }
    let size = ((managed_end.as_u64().saturating_sub(managed_start.as_u64())) as usize / PAGE_SIZE)
        + BITS_PER_BYTE;
    let bytes = bitmap_bytes_for_frames(size);
    let mut v = alloc::vec::Vec::new();
    v.resize(bytes, 0u8);
    let bitmap = v.leak().as_mut_ptr();
    let own = match super::own_frames::own_frames(bitmap, bytes) {
        Some(own) => own,
        // x86_64 runs on the loader tables here, which map the heap.
        None if cfg!(target_arch = "x86_64") => return Err(PhysAllocError::InvalidBitmapPointer),
        // The preview arches' early walk is not proved here: said, not fatal.
        None => {
            crate::sys::serial::println(b"[MEM] bitmap frames not found; left unreserved");
            alloc::vec::Vec::new()
        }
    };
    /*
     * Init and the reservation of its own frames, and of the holes of the map,
     * under one hold of the lock: no allocation on another cpu or in a
     * handler can come between and take a frame the bitmap, the image or
     * the loader stands on.
     */
    locked(|state| {
        // SAFETY: the leaked vector is `bytes` bytes that nothing frees and
        // nothing else names: the allocator for the life of the kernel.
        unsafe { init_with_bitmap(state, managed_start, managed_end, bitmap, bytes)? };
        for frame in own {
            reserve_range(state, frame, frame + PAGE_SIZE as u64);
        }
        if let Some(sorted) = usable {
            keep_usable_in(state, sorted);
        }
        Ok(())
    })
}
