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

//! Whole free pages given back after a peak. A run of free pages is taken
//! out of the heap as a block of its own, which the allocator then never
//! reads or writes, and unmapped, so its frames go back to the kernel.
//! When the heap next runs short, every parked run is mapped again at its own
//! address and freed into the heap before any new range is mapped. With memory
//! short a run stays parked, whole or in part, and its room comes back once
//! memory does. Only pages another mapping took meanwhile stay out.

use core::alloc::{GlobalAlloc, Layout};
use core::sync::atomic::{AtomicUsize, Ordering};

use super::regions::Regions;
use crate::mem::{mk_mmap, mk_munmap};

pub const PAGE: usize = 4096;
/// The least run given back, so a run reused costs one map of some size.
pub const RUN: usize = 1 << 20;
/// The most one run holds: one map call takes it back (span.rs PIECE).
pub const RUN_MAX: usize = 64 << 20;
/// Free bytes the heap keeps after giving back, so a capsule that frees
/// and takes the same buffers each frame never maps them again.
pub const KEEP: usize = 16 << 20;
/// MkMmap's answer (EINVAL) for an address something is mapped at.
const TAKEN: isize = -22;
/// The most runs parked at once.
pub const SLOTS: usize = 32;

static AT: [AtomicUsize; SLOTS] = [const { AtomicUsize::new(0) }; SLOTS];
static LEN: [AtomicUsize; SLOTS] = [const { AtomicUsize::new(0) }; SLOTS];

/// The bytes free in every region of the heap.
fn free_bytes(regions: &Regions) -> usize {
    let n = regions.count.load(Ordering::Acquire);
    regions.heaps[..n].iter().map(|h| h.lock().free()).sum()
}

/// The bytes to give back with `free` bytes free in the heap: all but KEEP,
/// in whole runs. Pure.
pub fn to_give(free: usize) -> usize {
    free.saturating_sub(KEEP) / RUN * RUN
}

/// The size of the next run to try for `left` bytes still to give: the
/// largest power of two up to RUN_MAX within it, none under RUN. Pure.
pub fn next_run(left: usize) -> Option<usize> {
    let top = left.min(RUN_MAX);
    (top >= RUN).then(|| 1usize << (usize::BITS - 1 - top.leading_zeros()))
}

/// Give back what `to_give` says, a run at a time; the bytes given. The
/// caller holds GROWING, so no growth or unpark runs beside it. A run that
/// meets one already parked in the same region joins its slot, up to RUN_MAX,
/// so a work area freed a piece at a time (the 1 MiB pieces of Argon2) goes
/// back whole and does not spend every slot on its first pieces.
pub(super) fn park(regions: &Regions) -> usize {
    let (mut left, mut given) = (to_give(free_bytes(regions)), 0);
    while let Some(mut run) = next_run(left) {
        let (block, layout) = loop {
            let Ok(layout) = Layout::from_size_align(run, PAGE) else { return given };
            // SAFETY: a valid layout; the block is ours until unpark frees it.
            let p = unsafe { regions.alloc(layout) };
            if !p.is_null() || run == RUN {
                break (p, layout);
            }
            run /= 2;
        };
        if block.is_null() {
            break;
        }
        let at = block as usize;
        let slot = joins(regions, at, run).or_else(free_slot);
        let Some(slot) = slot else {
            // SAFETY: the block came from `regions` in this layout and is still mapped.
            unsafe { regions.dealloc(block, layout) };
            break;
        };
        if mk_munmap(block, run) != 0 {
            // SAFETY: the block came from `regions` in this layout and is still mapped.
            unsafe { regions.dealloc(block, layout) };
            break;
        }
        let (start, len) =
            joined(AT[slot].load(Ordering::Relaxed), LEN[slot].load(Ordering::Relaxed), at, run);
        AT[slot].store(start, Ordering::Relaxed);
        LEN[slot].store(len, Ordering::Relaxed);
        (left, given) = (left.saturating_sub(run), given + run);
    }
    given
}

/// The slot whose parked run `run` bytes at `at` meet, end to start or
/// start to end, in the same region, while the two stay within RUN_MAX.
fn joins(regions: &Regions, at: usize, run: usize) -> Option<usize> {
    (0..SLOTS).find(|&s| {
        let (start, len) = (AT[s].load(Ordering::Relaxed), LEN[s].load(Ordering::Relaxed));
        len != 0 && meets(start, len, at, run) && regions.same_region(start, at)
    })
}

fn free_slot() -> Option<usize> {
    (0..SLOTS).find(|&s| LEN[s].load(Ordering::Relaxed) == 0)
}

/// Whether `run` at `at` meets the parked `len` at `start`, one right after
/// the other, and the two together stay within RUN_MAX. Pure.
pub fn meets(start: usize, len: usize, at: usize, run: usize) -> bool {
    (start + len == at || at + run == start) && len + run <= RUN_MAX
}

/// The run a slot holds once `run` at `at` is parked in it: the new run when
/// the slot is empty, else the two joined. Pure.
pub fn joined(start: usize, len: usize, at: usize, run: usize) -> (usize, usize) {
    if len == 0 {
        (at, run)
    } else {
        (start.min(at), len + run)
    }
}

/// What `unpark` found.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Back {
    /// This many bytes are in the heap again.
    Bytes(usize),
    /// Nothing is parked.
    Empty,
    /// The kernel has not even RUN bytes for a run, which stays parked.
    Short,
}

/// Map a parked run again at its address and free it into the heap, or, with
/// memory short, as much of its front as the kernel backs, the rest staying
/// parked. A piece another mapping holds is out of the heap for good.
/// GROWING held by the caller, who maps no new range before `Empty`: the
/// kernel hands freed addresses out again, so a new range could land in a
/// run still parked.
pub(super) fn unpark(regions: &Regions) -> Back {
    for slot in 0..SLOTS {
        let mut left = LEN[slot].load(Ordering::Relaxed);
        let mut at = AT[slot].load(Ordering::Relaxed);
        let mut run = left;
        while left > 0 {
            let Ok(piece) = Layout::from_size_align(run, PAGE) else { return Back::Short };
            let got = mk_mmap(at as *mut u8, run, 0x1 | 0x2, 0x02 | 0x20, -1, 0);
            if got as usize == at {
                AT[slot].store(at + run, Ordering::Relaxed);
                LEN[slot].store(left - run, Ordering::Relaxed);
                // SAFETY: these pages are the front of a block of `regions`,
                // parked and never freed; they are mapped again, fresh, and
                // the slot no longer holds them.
                unsafe { regions.dealloc(got, piece) };
                return Back::Bytes(run);
            }
            if run > RUN {
                run = run / 2 / RUN * RUN;
                continue;
            }
            if got as isize != TAKEN {
                AT[slot].store(at, Ordering::Relaxed);
                LEN[slot].store(left, Ordering::Relaxed);
                return Back::Short;
            }
            (at, left) = (at + RUN, left - RUN);
            run = left;
        }
        LEN[slot].store(0, Ordering::Relaxed);
    }
    Back::Empty
}

/// No run parked: the heap as bound.
pub(super) fn none() {
    LEN.iter().for_each(|l| l.store(0, Ordering::Relaxed));
}
