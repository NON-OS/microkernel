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
//! from the state of the allocator (`AllocatorState::bits`), which owns the bytes;
//! every bit access below checks its index against the frame count, so no
//! caller can reach a byte past the bitmap.

use core::marker::PhantomData;

use super::super::constants::BITS_PER_BYTE;
use super::index::{bit_mask, byte_of};

pub(in super::super) struct Bits<'a> {
    ptr: *mut u8,
    len: usize,
    _state: PhantomData<&'a mut u8>,
}

impl<'a> Bits<'a> {
    /// # Safety
    ///
    /// `ptr` is valid for reads and writes of `len.div_ceil(BITS_PER_BYTE)` bytes for
    /// `'a`, and nothing else reads or writes those bytes meanwhile.
    pub(in super::super) unsafe fn new(ptr: *mut u8, len: usize) -> Self {
        Bits { ptr, len, _state: PhantomData }
    }

    /// Bits in the map: the frames of the managed span.
    pub(in super::super) fn len(&self) -> usize {
        self.len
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
        unsafe { at.write_volatile(at.read_volatile() | bit_mask(i)) }
    }

    pub(in super::super) fn clear(&mut self, i: usize) {
        let at = self.byte(i);
        // SAFETY: as in `set`: inside the bitmap, and the only access.
        unsafe { at.write_volatile(at.read_volatile() & !bit_mask(i)) }
    }

    /// Every frame free: each byte of the map zeroed.
    pub(in super::super) fn zero(&mut self) {
        for b in 0..self.len.div_ceil(BITS_PER_BYTE) {
            // SAFETY: b < len.div_ceil(BITS_PER_BYTE), inside the bytes `new` caller
            // made valid for writes for 'a; &mut self, the only access.
            unsafe { self.ptr.add(b).write_volatile(0) }
        }
    }
}
