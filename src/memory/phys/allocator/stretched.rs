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

//! The claim that keeps a reserve and the free that reports, each in holds of
//! the lock of the allocator (`locked`, interrupts off while held). After
//! every hold of a search that does not end it the lock is let go and
//! shootdowns are served, and after every eighth such hold the searcher
//! yields. The spin lock is not fair, so a page fault spinning on another
//! CPU waits at most eight holds of one searcher: each a stretch that reads
//! at most `SCAN_WORDS` words of the map, or a claim that reads at most
//! `RUN_MAX / 64` words and sets at most `RUN_MAX` bits, one at a time
//! (keeping.rs, keeping_claim.rs; ADR 0004, alloc page, and C3 of the
//! fourth review page). A reported free holds the lock for one zero unit
//! of `ZERO_UNIT` frames at a time and for a last hold that reads at most
//! `RUN_MAX / 64` words and clears at most `RUN_MAX` bits, one at a time;
//! it does not yield between its holds (reported.rs).

use core::sync::atomic::{AtomicBool, Ordering};

use super::super::error::{PhysAllocError, PhysAllocResult};
use super::super::types::{AllocFlags, AllocatorState, Frame};
use super::alloc::allocate_frame;
use super::api::{locked, locked_counted};
use super::free_run::FreeReport;
use super::hold::Hold;
use super::promised::Promise;

/// Holds of a search between two yields.
pub(crate) const YIELD_EVERY: u32 = 8;

pub(super) struct Locked;

impl Hold for Locked {
    fn hold<R>(&mut self, f: impl FnOnce(&mut AllocatorState) -> R) -> R {
        locked(f)
    }

    fn hold_counted<R>(&mut self, f: impl FnOnce(&mut AllocatorState, &mut usize) -> R) -> R {
        locked_counted(f)
    }

    fn between(&mut self, hold: u32) {
        crate::smp::serve_shootdowns();
        if hold % YIELD_EVERY == 0 {
            crate::sched::yield_now();
        }
    }
}

/// Claim `pages` frames in a row from the top, only when `FRAME_RESERVE +
/// keep` frames stay free after it, checked in the hold that sets the bits
/// with sums that refuse on overflow. `flags` is `HIGH` alone: a run is
/// searched from the top and never zeroed at claim, so the hold stays
/// bounded. `UnsupportedFlags` for other flags, `ZeroFrameCount` for no
/// pages, `RunTooLong` past `RUN_MAX` frames, else `OutOfMemory` when the
/// reserve would break or no run is found (keeping.rs).
pub fn phys_alloc_contiguous_keeping(
    pages: usize,
    flags: AllocFlags,
    keep: usize,
) -> PhysAllocResult<u64> {
    if flags != AllocFlags::HIGH {
        return Err(PhysAllocError::UnsupportedFlags);
    }
    let reserve = crate::elf::loader::FRAME_RESERVE as usize;
    super::keeping::claim_keeping(&mut Locked, pages, reserve, keep)
}

/// Zero the whole run, then free it, and say what the free came to
/// (reported.rs): `Freed`; `Kept` by the quarantine, which zeroes the whole
/// run when its hold ends and only then frees it; or `Refused`.
pub fn phys_free_contiguous_reported(phys_addr: u64, frame_count: usize) -> FreeReport {
    super::reported::free_reported(&mut Locked, phys_addr, frame_count)
}

/// Frames promised to one load (promised.rs), given back on drop. The
/// loader reaches it through frame_alloc, which counts each frame taken.
#[must_use = "the promise is given back as soon as it is dropped"]
pub(crate) struct PhysPromise(Promise);

impl PhysPromise {
    /// `pages` frames promised with `keep` left beyond every promise.
    pub(in crate::memory) fn new(pages: usize, keep: usize) -> Option<Self> {
        Promise::make(&mut Locked, pages, keep).map(Self)
    }

    /// One frame of the promise; None once all are taken or none is free.
    pub(in crate::memory) fn frame(&mut self) -> Option<Frame> {
        let (frame, broken) = self.0.take(&mut Locked, |s| allocate_frame(s, AllocFlags::EMPTY));
        if broken {
            broken_count();
        }
        frame
    }
}

impl Drop for PhysPromise {
    fn drop(&mut self) {
        if self.0.give_back(&mut Locked) {
            broken_count();
        }
    }
}

/// A count that went below the takes of a promise: a bug in this file or
/// its callers, reported once and kept at 0 rather than wrapped.
fn broken_count() {
    static SAID: AtomicBool = AtomicBool::new(false);
    if !SAID.swap(true, Ordering::Relaxed) {
        crate::sys::serial::println(b"[PHYS] promised frames below the takes of a promise");
    }
}
