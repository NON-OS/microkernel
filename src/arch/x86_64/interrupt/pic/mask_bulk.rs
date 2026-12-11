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

//! Bulk PIC masking: `get_masks` reads the cached mask atomics, and
//! `mask_all_internal` masks every line on both PICs.

use super::constants::*;
use super::io::*;
use super::state::*;
use core::sync::atomic::Ordering;

pub fn get_masks() -> (u8, u8) {
    (MASTER_MASK.load(Ordering::Acquire), SLAVE_MASK.load(Ordering::Acquire))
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
