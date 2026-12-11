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


//! The window of the allocator, its state and where a range may not go.

use super::alloc::vec::Vec;

use super::windows;

pub(super) const PAGE_SIZE: u64 = 4096;
// Must sit above the PIE load window so an anonymous mmap never lands on
// the image of a capsule: ELF bases span [DEFAULT_PIE_BASE, + EXEC range]
// = [0x40_0000, 0x4040_0000) and images extend further, so the old
// 0x4000_0000 base let the heap map over a capsule loaded near the top.
pub(super) const USER_MMAP_BASE: u64 = 0x0000_8000_0000;
pub(super) const USER_MMAP_END: u64 = 0x0000_7000_0000_0000;

#[derive(Clone, Copy)]
pub(super) struct Range {
    pub(super) base: u64,
    pub(super) pages: u64,
}

pub struct MmapVa {
    pub(super) bump: u64,
    pub(super) free: Vec<Range>,
    pub(super) allocated: Vec<Range>,
    /// The bases of the allocated ranges that carry guard pages, sorted.
    pub(super) guarded: Vec<u64>,
}

impl MmapVa {
    pub const fn new() -> Self {
        Self { bump: USER_MMAP_BASE, free: Vec::new(), allocated: Vec::new(), guarded: Vec::new() }
    }

}

/// The first base at or after `addr` whose `bytes` touch neither of the
/// broker device windows, which lie inside the window of this allocator. A range
/// handed out over one was a page teardown and scrub took for a device and
/// never zeroed or freed (NKA-2026-041). The windows are in address order,
/// so one pass steps past each in turn.
pub(super) fn past_device_windows(addr: u64, bytes: u64) -> Option<u64> {
    let mut base = addr;
    for (lo, hi) in [
        (windows::USER_MMIO_BASE, windows::USER_MMIO_END),
        (windows::USER_DMA_BASE, windows::USER_DMA_END),
    ] {
        let end = base.checked_add(bytes)?;
        if base < hi && end > lo {
            base = hi;
        }
    }
    Some(base)
}
