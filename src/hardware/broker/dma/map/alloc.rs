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

//! `alloc_and_zero`: takes physically contiguous frames for a DMA grant
//! from the uncached pool or the allocator, trims them to whole grant units
//! and zeroes them through the direct map.

use super::super::pool;
use super::take::take;
use crate::hardware::broker::dma::types::DmaMapError;
use crate::hardware::broker::dma::unit_rule::{asked, grant_unit, trim, FRAME};
use crate::memory::phys::free_contiguous;

// Allocate `pages` physically-contiguous frames (take.rs says from where)
// and re-scrub them through the direct map: the ZERO of the allocator is
// best-effort, the volatile loop here is what holds.
pub(super) fn alloc_and_zero(
    pages: u64,
    length: u64,
    dma_flags: u32,
    uncached_frames: bool,
) -> Result<u64, DmaMapError> {
    let unit = grant_unit(crate::memory::iommu::capabilities().page_sizes);
    let want = asked(pages, unit).ok_or(DmaMapError::BadLength)?;
    let raw = if uncached_frames {
        pool::uncached_alloc(want as usize)
    } else {
        take(want as usize, dma_flags)
    };
    let raw = raw.ok_or(DmaMapError::NoMemory)?;
    // The frames before the first unit boundary and those past the grant
    // go back at once: the grant holds whole units and nothing else.
    let Some((phys_start, head)) = trim(raw, unit) else {
        free(raw, want);
        return Err(DmaMapError::NoMemory);
    };
    if head > 0 {
        free(raw, head);
    }
    let tail = want - head - pages;
    if tail > 0 {
        free(phys_start + pages * FRAME, tail);
    }
    super::zero::zero_run(phys_start, length);
    Ok(phys_start)
}

/// Give back frames `alloc_and_zero` handed out, to the pool they came from:
/// the uncached, low or display pool, or the general allocator. Freeing a pool
/// frame into the general allocator would hand it out twice.
pub(super) fn free(phys_start: u64, pages: u64) {
    let pages = pages as usize;
    if !pool::give_back(phys_start, pages) {
        let _ = free_contiguous(phys_start, pages);
    }
}

pub(super) use crate::hardware::broker::dma::placement::fits_below_4g;
