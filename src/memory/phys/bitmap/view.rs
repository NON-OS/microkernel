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

//! The frame bitmap of the allocator through one bounds-checked handle: one bit
//! per frame of the managed span, set while the frame is in use. Built only
//! from the state of the allocator (`AllocatorState::bits`), which owns the bytes
//! and the count of free frames; every bit access below checks its index
//! against the frame count, so no caller can reach a byte past the bitmap,
//! and every change of a bit moves the count with it, so the count is the
//! number of clear bits after any sequence of changes.

use super::super::constants::BITS_PER_BYTE;
use super::index::{bit_mask, byte_of};

pub(in super::super) struct Bits<'a> {
    ptr: *mut u8,
    len: usize,
    free: &'a mut usize,
}

impl<'a> Bits<'a> {
    /// # Safety
    ///
    /// `ptr` is valid for reads and writes of `len.div_ceil(BITS_PER_BYTE)` bytes for
    /// `'a`, and nothing else reads or writes those bytes meanwhile. `free`
    /// is the number of clear bits among the first `len`.
    pub(in super::super) unsafe fn new(ptr: *mut u8, len: usize, free: &'a mut usize) -> Self {
        Bits { ptr, len, free }
    }

    /// Bits in the map: the frames of the managed span.
    pub(in super::super) fn len(&self) -> usize {
        self.len
    }

    /// Frames free: the clear bits of the map, kept by every change.
    pub(in super::super) fn free(&self) -> usize {
        *self.free
    }

    fn byte(&self, i: usize) -> *mut u8 {
        assert!(i < self.len, "frame bit {i} past the bitmap's {}", self.len);
        // SAFETY: i < len, so byte_of(i) < len.div_ceil(BITS_PER_BYTE), inside the bytes
        // `new` caller made valid for 'a.
        unsafe { self.ptr.add(byte_of(i)) }
    }

    /// Whether frame `i` is in use.
    pub(in super::super) fn test(&self, i: usize) -> bool {
        // SAFETY: `byte` checked i against the bitmap and returned a pointer
        // inside it, valid for reads for 'a.
        unsafe { self.byte(i).read_volatile() & bit_mask(i) != 0 }
    }

    pub(in super::super) fn set(&mut self, i: usize) {
        let at = self.byte(i);
        // SAFETY: `at` is inside the bitmap (checked by `byte`), valid for
        // reads and writes for 'a, and &mut self keeps this the only access.
        let old = unsafe { at.read_volatile() };
        if old & bit_mask(i) == 0 {
            *self.free = self.free.saturating_sub(1);
        }
        // SAFETY: the byte read above, inside the bitmap, reached only
        // through &mut self.
        unsafe { at.write_volatile(old | bit_mask(i)) }
    }

    pub(in super::super) fn clear(&mut self, i: usize) {
        let at = self.byte(i);
        // SAFETY: as in `set`: inside the bitmap, and the only access.
        let old = unsafe { at.read_volatile() };
        if old & bit_mask(i) != 0 {
            *self.free = self.free.saturating_add(1);
        }
        // SAFETY: the byte read above, inside the bitmap, reached only
        // through &mut self.
        unsafe { at.write_volatile(old & !bit_mask(i)) }
    }

    /// Bits `64 * k` to `64 * k + 63`, bit `i` of the map at bit `i % 64`
    /// of the word; a bit past the map reads as in use.
    pub(in super::super) fn word(&self, k: usize) -> u64 {
        let bytes = self.len.div_ceil(BITS_PER_BYTE);
        let first = k.saturating_mul(8);
        let mut w = 0u64;
        for b in 0..8usize.min(bytes.saturating_sub(first)) {
            // SAFETY: first + b < bytes, inside the bytes `new` caller made
            // valid for reads for 'a.
            w |= u64::from(unsafe { self.ptr.add(first + b).read_volatile() }) << (8 * b);
        }
        let valid = self.len.saturating_sub(k.saturating_mul(64));
        if valid < 64 {
            w |= !0u64 << valid;
        }
        w
    }

    /// Every frame free: each byte of the map zeroed.
    pub(in super::super) fn zero(&mut self) {
        for b in 0..self.len.div_ceil(BITS_PER_BYTE) {
            // SAFETY: b < len.div_ceil(BITS_PER_BYTE), inside the bytes `new` caller
            // made valid for writes for 'a; &mut self, the only access.
            unsafe { self.ptr.add(b).write_volatile(0) }
        }
        *self.free = self.len;
    }
}
