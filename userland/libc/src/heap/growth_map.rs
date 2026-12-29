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
//! One growth (growth.rs): the range a block of a layout fits in, mapped and
//! added. A step the kernel refuses whole is asked again at half the size,
//! down to what the block needs, since a heap with room under its cap should
//! not fail a small block because the kernel could not give one large range.

use core::alloc::Layout;
use core::sync::atomic::Ordering;

use super::growth::{need, step_max, step_within, CAP, MAPPED};
use super::regions::Regions;

/// Why a growth did not happen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    /// The block does not fit under the cap.
    Cap,
    /// No region slot is left for a range that might not meet the last.
    Table,
    /// The kernel refused the range at every size down to the need of the block.
    Kernel,
}

/// Grow for a block of `layout`, GROWING held by the caller.
pub(super) fn grow_once(regions: &Regions, layout: Layout) -> Result<(), Why> {
    let mapped = MAPPED.load(Ordering::Relaxed);
    let least = need(layout).checked_next_multiple_of(4096).unwrap_or(usize::MAX);
    let most = step_max(regions.count());
    let mut bytes =
        step_within(mapped, CAP.load(Ordering::Relaxed), need(layout), most).ok_or(Why::Cap)?;
    // Refused before mapping: whether the range would meet the last region is
    // unknown until it is mapped, and this way nothing is left to undo.
    if regions.full() {
        return Err(Why::Table);
    }
    let base = loop {
        if let Some(base) = super::span::map(bytes) {
            break base;
        }
        if bytes <= least {
            return Err(Why::Kernel);
        }
        bytes = (bytes / 2).next_multiple_of(4096).max(least);
    };
    // SAFETY: span::map returned `bytes` of fresh private memory, writable,
    // mapped for the run; GROWING is held, so no other add runs; the table had
    // a slot, so the range is always taken.
    if !unsafe { regions.add(base, bytes) } {
        return Err(Why::Table);
    }
    MAPPED.store(mapped + bytes, Ordering::Relaxed);
    super::stats::grew(bytes);
    Ok(())
}
