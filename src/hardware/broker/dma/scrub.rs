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

//! `scrub`: zeroes a released DMA run through the direct map before its
//! frames go back to the allocator.

use crate::memory::layout::DIRECTMAP_BASE;

// Scrub the page through the kernel direct map before returning
// the frame to the global allocator. The next consumer of this
// frame must not see whatever the previous holder left there.
//
// SAFETY: `physical_start` came from
// `allocate_frame` and is only ever referenced through the broker
// grant table. The grant is removed from the records before this
// runs, so no other path can race on the same VA.
pub(super) fn scrub(physical_start: u64, length: u64) {
    let kva = (DIRECTMAP_BASE + physical_start) as *mut u64;
    let words = (length / 8) as usize;
    // SAFETY: as the comment of the function says, the run is the broker alone,
    // mapped at DIRECTMAP_BASE, and `words` stays inside it.
    unsafe {
        for i in 0..words {
            core::ptr::write_volatile(kva.add(i), 0);
        }
    }
}
