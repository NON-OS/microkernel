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

//! The unit a DMA grant is placed in, pure: kernel_proofs::dma_placement.
//!
//! A remapping unit installs leaves of the sizes `IommuCapabilities::
//! page_sizes` names, bit k for 2^k bytes; an Apple DART installs 16 KiB
//! leaves only. A grant is mapped whole, so it takes whole leaves: its
//! length is rounded up to the smallest leaf, its frames start on a leaf
//! boundary, and its IOVA does too. No leaf then holds frames of two
//! grants, or of a grant and anything else. A unit of 4 KiB leaves, or none
//! in force, places grants as it always has.

/// The frame the allocators hand out.
pub(crate) const FRAME: u64 = 4096;

/// The smallest leaf `page_sizes` names, and never less than a frame.
pub(crate) const fn grant_unit(page_sizes: u64) -> u64 {
    let low = page_sizes & page_sizes.wrapping_neg();
    if low < FRAME {
        FRAME
    } else {
        low
    }
}

/// `length` rounded up to whole units; None past the top of u64.
pub(crate) const fn rounded(length: u64, unit: u64) -> Option<u64> {
    match length.checked_add(unit - 1) {
        Some(x) => Some(x & !(unit - 1)),
        None => None,
    }
}

/// The frames to take so that `pages` frames starting on a unit boundary
/// lie inside them: one unit worth more, less a frame.
pub(crate) const fn asked(pages: u64, unit: u64) -> Option<u64> {
    pages.checked_add(unit / FRAME - 1)
}

/// In a run of frames starting at `start`, the first unit boundary and the
/// frames before it. None past the top of u64.
pub(crate) const fn trim(start: u64, unit: u64) -> Option<(u64, u64)> {
    match start.checked_add(unit - 1) {
        Some(x) => {
            let at = x & !(unit - 1);
            Some((at, (at - start) / FRAME))
        }
        None => None,
    }
}

/// Whether every `(phys, len)` run starts on a unit boundary and is whole
/// units long: what a unit of `unit`-byte leaves can map without one leaf
/// reaching frames outside the runs. Every run fits 4 KiB frames.
pub(crate) fn whole_units(runs: &[(u64, u64)], unit: u64) -> bool {
    runs.iter().all(|&(phys, len)| phys & (unit - 1) == 0 && len & (unit - 1) == 0)
}
