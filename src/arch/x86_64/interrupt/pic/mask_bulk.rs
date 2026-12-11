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

//! Bulk PIC masking: `mask_all`, `get_masks` from the cached mask atomics,
//! and the unsafe `set_masks`, whose caller vouches that every opened line
//! has a handler.

use super::constants::*;
use super::io::*;
use super::state::*;
use core::sync::atomic::Ordering;

pub fn mask_all() {
    // SAFETY: masking every line only stops the 8259 raising interrupts.
    unsafe {
        mask_all_internal();
    }
}

pub fn get_masks() -> (u8, u8) {
    (MASTER_MASK.load(Ordering::Acquire), SLAVE_MASK.load(Ordering::Acquire))
}

/// # Safety
/// Every line `master` and `slave` leave unmasked has a handler installed.
pub unsafe fn set_masks(master: u8, slave: u8) {
    // SAFETY: the 8259 data ports take the mask (OCW1) here; which lines it
    // opens is the contract of this fn. Port I/O touches no memory.
    unsafe {
        outb(PIC1_DATA, master);
        outb(PIC2_DATA, slave);
        MASTER_MASK.store(master, Ordering::Release);
        SLAVE_MASK.store(slave, Ordering::Release);
    }
}

#[inline]
pub(crate) unsafe fn mask_all_internal() {
    // SAFETY: OCW1 of all ones masks every line; port I/O touches no memory.
    unsafe {
        outb(PIC1_DATA, 0xFF);
        outb(PIC2_DATA, 0xFF);
        MASTER_MASK.store(0xFF, Ordering::Release);
        SLAVE_MASK.store(0xFF, Ordering::Release);
    }
}
