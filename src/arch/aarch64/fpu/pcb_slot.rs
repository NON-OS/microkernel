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

//! `PcbArchFpu`: the FP slot a PCB carries, in an `UnsafeCell` reached only
//! by the CPU running the process.

use core::cell::UnsafeCell;

use super::slot::FpSimdSlot;

#[repr(transparent)]
pub struct PcbArchFpu {
    inner: UnsafeCell<FpSimdSlot>,
}

// SAFETY: the slot is reached only through current::with_slot, by the CPU
// running the process, never from two places at once (see there).
unsafe impl Sync for PcbArchFpu {}

impl PcbArchFpu {
    pub const fn zeroed() -> Self {
        Self { inner: UnsafeCell::new(FpSimdSlot::zeroed()) }
    }

    pub fn slot_ptr(&self) -> *mut FpSimdSlot {
        self.inner.get()
    }
}
