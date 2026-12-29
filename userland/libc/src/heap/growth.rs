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
//! starts at FLOOR and pages it never needs are never backed. Each step
//! doubles what is mapped (one MiB, then two, four, eight, sixteen) up to
//! STEP_MAX. A failure to grow is a null from the allocator, never a panic
//! in it. Mapping holds no
//! the lock of the region, only GROWING, which lets one thread grow at a time. A block
//! larger than a piece is mapped as pieces that must meet (span::map), and is
//! a null when they do not.

use core::alloc::Layout;
use core::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use super::error::HeapError;
use super::park::Back;
use super::regions::Regions;
use crate::mem::mk_munmap;

/// A heap start (or its cap, if smaller), and the least one growth maps
/// unless a single block needs more.
pub const FLOOR: usize = 1 << 20;
/// The most one growth maps unless a single block needs more.
pub const STEP_MAX: usize = 64 << 20;
const PAGE: usize = 4096;

pub(super) static CAP: AtomicUsize = AtomicUsize::new(0);
/// The most one growth maps in this process (set_step_max), STEP_MAX unless set.
static MOST: AtomicUsize = AtomicUsize::new(STEP_MAX);
pub(super) static MAPPED: AtomicUsize = AtomicUsize::new(0);
static GROWING: AtomicBool = AtomicBool::new(false);

/// The bytes to map for a block that needs `need` bytes in a fresh range,
/// with `mapped` of `cap` mapped already: the heap doubles, at least FLOOR
/// and at most STEP_MAX a step, never less than the block needs and never
/// past the cap. None when the block cannot fit under the cap.
pub fn step(mapped: usize, cap: usize, need: usize) -> Option<usize> {
    step_within(mapped, cap, need, STEP_MAX)
}

/// `step`, each step at most `most` (FLOOR to STEP_MAX) unless a single block
/// needs more: past `most` the heap grows by `most`, so what is mapped stays
/// within a step of what is used.
pub fn step_within(mapped: usize, cap: usize, need: usize, most: usize) -> Option<usize> {
    let room = cap.saturating_sub(mapped) / PAGE * PAGE;
    let need = need.checked_next_multiple_of(PAGE)?;
    if need == 0 || need > room {
        return None;
    }
    let most = most.clamp(FLOOR, STEP_MAX);
    Some(need.max(mapped.clamp(FLOOR, most).min(room)))
}

/// Bound each growth of this heap to `bytes` (within FLOOR and STEP_MAX):
/// a capsule whose heap holds much of a small machine maps closer to what
/// it uses.
pub fn set_step_max(bytes: usize) {
    MOST.store(bytes.clamp(FLOOR, STEP_MAX), Ordering::Relaxed);
}

/// The most one growth maps in a heap of `regions` regions: the bound of
/// this process while half the region slots are left, STEP_MAX past that.
/// Ranges that never meet take a slot each, and small steps alone would run
/// out of slots long before the cap.
pub fn step_max(regions: usize) -> usize {
    if regions < super::regions::MAX / 2 {
        MOST.load(Ordering::Relaxed)
    } else {
        STEP_MAX
    }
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
    super::park::none();
}

/// `grow`: map `bytes` and add them, raising the cap by as much.
pub(super) fn by_hand(regions: &Regions, bytes: usize) -> Result<(), HeapError> {
    while GROWING.swap(true, Ordering::Acquire) {
        crate::mk_yield();
    }
    // Every parked run first, as for_layout: no new range lands in one.
    let all_back = loop {
        match take_back(regions) {
            Back::Bytes(_) => {}
            other => break other == Back::Empty,
        }
    };
    let r = match all_back.then(|| super::span::piece(bytes)).flatten() {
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

/// Map and add a range a block of `layout` fits in (growth_map.rs). True when
/// the heap grew, or another thread was growing it (waited for, yielding), so
/// the caller tries again; false, said on the log (failed.rs), only when the
/// cap, the kernel or the region table refuses.
pub(super) fn for_layout(regions: &Regions, layout: Layout) -> bool {
    if GROWING.swap(true, Ordering::Acquire) {
        while GROWING.load(Ordering::Acquire) {
            crate::mk_yield();
        }
        return true;
    }
    // A run given back after a peak comes back before any new range.
    let grew = match take_back(regions) {
        Back::Bytes(_) => Ok(()),
        Back::Short => Err(super::growth_map::Why::Kernel),
        Back::Empty => super::growth_map::grow_once(regions, layout),
    };
    GROWING.store(false, Ordering::Release);
    grew.map_err(|why| super::failed::say(regions, layout, why)).is_ok()
}

/// One parked run back in the heap (park.rs), counted as mapped again.
fn take_back(regions: &Regions) -> Back {
    let back = super::park::unpark(regions);
    if let Back::Bytes(n) = back {
        MAPPED.fetch_add(n, Ordering::Relaxed);
        super::stats::grew(n);
    }
    back
}

/// Give whole free pages back past what the heap keeps (park.rs), unless a
/// growth runs now; the bytes given.
pub(super) fn trim(regions: &Regions) -> usize {
    if GROWING.swap(true, Ordering::Acquire) {
        return 0;
    }
    let given = super::park::park(regions);
    MAPPED.fetch_sub(given, Ordering::Relaxed);
    super::stats::gave_back(given);
    GROWING.store(false, Ordering::Release);
    given
}
