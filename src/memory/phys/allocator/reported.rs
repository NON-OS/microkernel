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

//! The free of a run that reports what it came to, with every frame of the
//! run zeroed before any is freed (ADR 0004, alloc page, the free result).
//! The run is checked whole first, as free_contiguous checks it, and is at
//! most `RUN_MAX` frames; then it is zeroed `ZERO_UNIT` frames per hold, and
//! freed in a last hold that asks everything again (free_run.rs). Each hold
//! that zeroes or frees asks the quarantine first: a run a device may still
//! reach is kept whole, its free recorded with `zero`, so the release of its
//! hold zeroes the whole run before it is freed (quarantine.rs). No frame is
//! written while a hold meets the run, and none is freed before all are
//! zeroed.

use super::super::bitmap;
use super::super::constants::PAGE_SIZE_U64;
use super::super::error::{PhysAllocError, PhysAllocResult};
use super::super::quarantine::{swallow, Swallowed};
use super::super::types::{AllocatorState, Frame};
use super::free_run::{free_run, run_of, FreeReport};
use super::hold::Hold;
use super::keeping::RUN_MAX;
use super::zeroing::zero_frame;

/// Frames zeroed in one hold: 64 KiB.
pub(crate) const ZERO_UNIT: usize = 16;

/// Zero the run of `frames` frames at `phys_addr`, then free it: `Freed`,
/// `Kept` by the quarantine, or `Refused` with what free_contiguous answers,
/// or `RunTooLong` past `RUN_MAX`.
pub(crate) fn free_reported(h: &mut impl Hold, phys_addr: u64, frames: usize) -> FreeReport {
    if frames == 0 {
        return FreeReport::Freed;
    }
    let first = match h.hold(|s| whole(s, phys_addr, frames)) {
        Ok(i) => i,
        Err(e) => return FreeReport::Refused(e),
    };
    let mut done = 0usize;
    while done < frames {
        let n = (frames - done).min(ZERO_UNIT);
        match h.hold(|s| unit(s, phys_addr, frames, first + done, n)) {
            Ok(true) => done += n,
            Ok(false) => return FreeReport::Kept,
            Err(e) => return FreeReport::Refused(e),
        }
    }
    h.hold(|s| free_run(s, phys_addr, frames, true))
}

/// Whether the quarantine keeps the run now; if so its free is recorded,
/// to be zeroed and made when the hold ends.
fn kept(phys_addr: u64, frames: usize) -> bool {
    swallow(Swallowed { start: phys_addr, frames: frames as u64, run: true, zero: true })
}

/// The first index of the run, checked whole as free_contiguous checks it,
/// and at most `RUN_MAX` frames.
fn whole(s: &mut AllocatorState, phys_addr: u64, frames: usize) -> PhysAllocResult<usize> {
    // A run past RUN_MAX is refused after the bounds and before one word of
    // the map is read under the hold (the C3 bound in work).
    run_of(s, phys_addr, frames, RUN_MAX)
}

/// Zero `n` frames from index `at`, still all in use; false, nothing
/// written, when the quarantine keeps the run now.
fn unit(
    s: &mut AllocatorState,
    addr: u64,
    frames: usize,
    at: usize,
    n: usize,
) -> PhysAllocResult<bool> {
    let start = s.frame_start;
    let bits = s.bits().ok_or(PhysAllocError::NotInitialized)?;
    if bitmap::is_range_allocated(&bits, at, n) != Some(true) {
        return Err(PhysAllocError::DoubleFree);
    }
    if kept(addr, frames) {
        return Ok(false);
    }
    let from = start.saturating_add((at as u64).saturating_mul(PAGE_SIZE_U64));
    for j in 0..n as u64 {
        zero_frame(Frame::new(from.saturating_add(j.saturating_mul(PAGE_SIZE_U64))));
    }
    Ok(true)
}
