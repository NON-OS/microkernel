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

//! Growth on exhaustion: when no region has room for a block, one more range
//! is mapped and added, up to the cap the capsule asked for, so a capsule
//! starts at FLOOR and pages it never needs are never backed. A failure to
//! grow is a null from the allocator, never a panic in it. Mapping holds no
//! the lock of the region, only GROWING, which lets one thread grow at a time. A block
//! larger than a piece is mapped as pieces that must meet (span::map), and is
//! a null when they do not.

use core::alloc::Layout;
use core::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use super::error::HeapError;
use super::regions::Regions;
use crate::mem::mk_munmap;

/// A heap start (or its cap, if smaller), and the most one growth maps
/// unless a single block needs more.
pub const FLOOR: usize = 8 << 20;
pub const STEP_MAX: usize = 64 << 20;
const PAGE: usize = 4096;

static CAP: AtomicUsize = AtomicUsize::new(0);
static MAPPED: AtomicUsize = AtomicUsize::new(0);
static GROWING: AtomicBool = AtomicBool::new(false);

/// The bytes to map for a block that needs `need` bytes in a fresh range,
/// with `mapped` of `cap` mapped already: the heap doubles, at least FLOOR
/// and at most STEP_MAX a step, never less than the block needs and never
/// past the cap. None when the block cannot fit under the cap.
pub fn step(mapped: usize, cap: usize, need: usize) -> Option<usize> {
    let room = cap.saturating_sub(mapped) / PAGE * PAGE;
    let need = need.checked_next_multiple_of(PAGE)?;
    if need == 0 || need > room {
        return None;
    }
    Some(need.max(mapped.clamp(FLOOR, STEP_MAX).min(room)))
}

/// What a block of `layout` can take from a fresh range: its size, its
/// alignment worst padding, and the words around of the free list it.
pub const fn need(layout: Layout) -> usize {
    layout.size().saturating_add(layout.align()).saturating_add(4 * size_of::<usize>())
}

/// The heap as bound: `mapped` bytes, growing to at most `cap`.
pub(super) fn bound(mapped: usize, cap: usize) {
    MAPPED.store(mapped, Ordering::Relaxed);
    CAP.store(cap.max(mapped), Ordering::Relaxed);
}

/// `grow`: map `bytes` and add them, raising the cap by as much.
pub(super) fn by_hand(regions: &Regions, bytes: usize) -> Result<(), HeapError> {
    while GROWING.swap(true, Ordering::Acquire) {
        crate::mk_yield();
    }
    let r = match super::span::piece(bytes) {
        None => Err(HeapError::MmapFailed),
        // SAFETY: as in grow_once: fresh memory for the run, GROWING held.
        Some(base) if !unsafe { regions.add(base, bytes) } => {
            mk_munmap(base, bytes);
            Err(HeapError::NotContiguous)
        }
        Some(_) => {
            MAPPED.fetch_add(bytes, Ordering::Relaxed);
            CAP.fetch_add(bytes, Ordering::Relaxed);
            super::stats::raised(bytes);
            Ok(())
        }
    };
    GROWING.store(false, Ordering::Release);
    r
}

/// Map and add a range a block of `layout` fits in. True when the heap grew,
/// or another thread was growing it (waited for, yielding), so the caller
/// tries again; false only when the cap, the kernel or the region table refuses.
pub(super) fn for_layout(regions: &Regions, layout: Layout) -> bool {
    if GROWING.swap(true, Ordering::Acquire) {
        while GROWING.load(Ordering::Acquire) {
            crate::mk_yield();
        }
        return true;
    }
    let grew = grow_once(regions, layout);
    GROWING.store(false, Ordering::Release);
    grew
}

fn grow_once(regions: &Regions, layout: Layout) -> bool {
    let mapped = MAPPED.load(Ordering::Relaxed);
    let Some(bytes) = step(mapped, CAP.load(Ordering::Relaxed), need(layout)) else {
        return false;
    };
    // Refused before mapping: whether the range would meet the last region is
    // unknown until it is mapped, and this way nothing is left to undo.
    if regions.full() {
        return false;
    }
    let Some(base) = super::span::map(bytes) else { return false };
    // SAFETY: span::map returned `bytes` of fresh private memory, writable,
    // mapped for the run; GROWING is held, so no other add runs; the table had
    // a slot, so the range is always taken.
    if !unsafe { regions.add(base, bytes) } {
        return false;
    }
    MAPPED.store(mapped + bytes, Ordering::Relaxed);
    super::stats::grew(bytes);
    true
}
