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

use super::super::bitmap::Bits;

#[derive(Debug)]
pub struct AllocatorState {
    pub(in crate::memory::phys) frame_start: u64,
    /* The bits of the bitmap: set only by init_with_bitmap, with bitmap_ptr. */
    pub(in crate::memory::phys) frame_count: usize,
    /* Frames of usable RAM in the span: the span less its holes. */
    pub(in crate::memory::phys) usable_frames: usize,
    pub(in crate::memory::phys) bitmap_ptr: *mut u8,
    pub(in crate::memory::phys) bitmap_bytes: usize,
    pub(in crate::memory::phys) next_hint: u64,
    pub(in crate::memory::phys) random_seed: u64,
    /* Clear bits of the bitmap, moved by every change of a bit (bitmap/view.rs). */
    pub(in crate::memory::phys) free: usize,
}

impl AllocatorState {
    pub const fn new() -> Self {
        Self {
            frame_start: 0,
            frame_count: 0,
            usable_frames: 0,
            bitmap_ptr: core::ptr::null_mut(),
            bitmap_bytes: 0,
            next_hint: 0,
            random_seed: 0,
            free: 0,
        }
    }

    pub fn is_initialized(&self) -> bool {
        self.frame_count > 0 && !self.bitmap_ptr.is_null()
    }

    /// Frames in the managed span.
    pub fn frame_count(&self) -> usize {
        self.frame_count
    }

    /// Frames free, read from the count, not the map: 0 before init.
    pub fn free_frames(&self) -> usize {
        self.free
    }

    /// The bitmap, or None before init. &mut self keeps it the only view.
    pub(in crate::memory::phys) fn bits(&mut self) -> Option<Bits<'_>> {
        if !self.is_initialized() {
            return None;
        }
        // SAFETY: bitmap_ptr and frame_count are private to memory::phys and
        // set together only by init_with_bitmap, whose caller promised
        // bitmap_bytes >= frame_count.div_ceil(8) bytes at bitmap_ptr, kept
        // for the life of the kernel and used by nothing else (checked there);
        // &mut self keeps every other view away while this one lives. `free`
        // is 0 until init zeroes the map through this view and sets it.
        Some(unsafe { Bits::new(self.bitmap_ptr, self.frame_count, &mut self.free) })
    }
}

impl Default for AllocatorState {
    fn default() -> Self {
        Self::new()
    }
}

// SAFETY: the raw bitmap pointer is the only field that is not Send. The
// bytes it names belong to this state alone (the contract of init_with_bitmap)
// and are reached only through `bits`, which takes &mut self, so moving the
// state moves the only way to them.
unsafe impl Send for AllocatorState {}
// SAFETY: through &self nothing reaches the bitmap (`bits` takes &mut self);
// the shared methods read plain fields.
unsafe impl Sync for AllocatorState {}
