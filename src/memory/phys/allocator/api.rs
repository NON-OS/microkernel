// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

extern crate alloc;
use super::super::bitmap;
use super::super::error::PhysAllocResult;
use super::super::types::{AllocFlags, AllocatorState, Frame, ZoneStats};
use super::{
    allocate_contiguous, allocate_frame, deallocate_frame, deallocate_frame_zeroed,
    free_contiguous, get_zone_stats, largest_free_run, managed_range, total_memory,
};
use spin::Mutex;

// The state, the frames promised to loads and not yet taken (promised.rs),
// and the least free count since boot (`Held`), under one lock.
static ALLOCATOR: Mutex<Held> = Mutex::new((AllocatorState::new(), 0, usize::MAX));

/// `f` on the state of the allocator under its lock, with interrupts off for as
/// long as it is held: a handler on this cpu that allocated would spin on
/// a lock its own cpu holds. Every taker goes through here; the lock is
/// private to this file so none can go round it.
pub(super) fn locked<R>(f: impl FnOnce(&mut AllocatorState) -> R) -> R {
    locked_counted(|state, _| f(state))
}

/// `locked`, with the count of frames promised beside the state.
pub(super) fn locked_counted<R>(f: impl FnOnce(&mut AllocatorState, &mut usize) -> R) -> R {
    held(|(state, promised, low)| {
        let answer = f(state, promised);
        lower(state, low);
        answer
    })
}

// The low water of the idle line of the stage books (ADR 0004): every taker
// comes through `locked_counted`, so no fall of the free count is missed.
#[cfg(feature = "nonos-staged-load")]
fn lower(state: &AllocatorState, low: &mut usize) {
    if state.is_initialized() {
        *low = (*low).min(state.free_frames());
    }
}

// Without `nonos-staged-load` nothing reads the low water.
#[cfg(not(feature = "nonos-staged-load"))]
fn lower(_: &AllocatorState, _: &mut usize) {}

/// The least count of free frames since the allocator was set up.
#[must_use]
pub fn phys_low_water() -> usize {
    held(|(_, _, low)| *low)
}

pub fn phys_allocate_frame(flags: AllocFlags) -> Option<Frame> {
    locked(|s| allocate_frame(s, flags))
}
pub fn phys_deallocate_frame(frame: Frame) -> PhysAllocResult<()> {
    locked(|s| deallocate_frame(s, frame))
}
/// Free `frame` zeroed, the zeroing under the lock of the allocator and after its
/// checks (alloc.rs, deallocate_frame_zeroed).
pub fn phys_free_zeroed(frame: Frame) -> PhysAllocResult<()> {
    locked(|s| deallocate_frame_zeroed(s, frame))
}
pub fn phys_alloc_contiguous(frame_count: usize, flags: AllocFlags) -> Option<u64> {
    locked(|s| allocate_contiguous(s, frame_count, flags))
}
pub fn phys_free_contiguous(phys_addr: u64, frame_count: usize) -> PhysAllocResult<()> {
    locked(|s| free_contiguous(s, phys_addr, frame_count))
}
#[inline]
pub fn phys_alloc(flags: AllocFlags) -> Option<Frame> {
    phys_allocate_frame(flags)
}
#[inline]
pub fn phys_free(frame: Frame) -> PhysAllocResult<()> {
    phys_deallocate_frame(frame)
}
pub fn phys_zone_stats() -> alloc::vec::Vec<(u32, ZoneStats)> {
    alloc::vec![(0, locked(|s| get_zone_stats(s)))]
}
pub fn phys_total_free_frames() -> usize {
    locked(|s| get_zone_stats(s)).frames_free
}
pub fn phys_total_memory() -> u64 {
    locked(|s| total_memory(s))
}
pub fn phys_largest_free_run() -> usize {
    locked(|s| largest_free_run(s))
}
pub fn phys_managed_range() -> (u64, u64) {
    locked(|s| managed_range(s))
}
pub fn phys_is_initialized() -> bool {
    locked(|s| s.is_initialized())
}

pub fn phys_find_first_free(start_from: usize) -> Option<usize> {
    locked(|s| bitmap::find_first_free(&s.bits()?, start_from))
}

type Held = (AllocatorState, usize, usize);

/// The one taker of the lock, with interrupts off while it is held.
fn held<R>(f: impl FnOnce(&mut Held) -> R) -> R {
    crate::arch::run_without_interrupts(|| {
        let mut held = ALLOCATOR.lock();
        f(&mut held)
    })
}
