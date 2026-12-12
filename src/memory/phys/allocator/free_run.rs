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

//! The free of a run in one hold of the lock of the allocator, with what it
//! came to: `free_contiguous` answers it as a result, and the reported free
//! (reported.rs) answers it whole.

use super::super::bitmap;
use super::super::constants::PAGE_SIZE_U64;
use super::super::error::{PhysAllocError, PhysAllocResult};
use super::super::quarantine::Swallowed;
use super::super::types::AllocatorState;

/// What a free of a run came to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FreeReport {
    /// Every frame of the run is free again.
    Freed,
    /// A device may still reach part of the run: the quarantine keeps every
    /// frame of it allocated, its free recorded (quarantine.rs).
    Kept,
    /// The free was refused: no frame of the run was freed.
    Refused(PhysAllocError),
}

/// The index of the first frame of the run of `frame_count` frames at
/// `phys_addr`, once the run is known to lie in the map and be all in use;
/// the refusal of a run that does not, in the order free_contiguous asks. A
/// run in the map longer than `limit` is refused before its bits are read.
pub(super) fn run_of(
    state: &mut AllocatorState,
    phys_addr: u64,
    frame_count: usize,
    limit: usize,
) -> PhysAllocResult<usize> {
    if !state.is_initialized() {
        return Err(PhysAllocError::NotInitialized);
    }
    let start = state.frame_start;
    let bits = state.bits().ok_or(PhysAllocError::NotInitialized)?;
    let offset = phys_addr.checked_sub(start).ok_or(PhysAllocError::AddressBelowRange)?;
    if offset % PAGE_SIZE_U64 != 0 {
        return Err(PhysAllocError::AddressNotAligned);
    }
    let start_idx = (offset / PAGE_SIZE_U64) as usize;
    let end_idx = start_idx.checked_add(frame_count).ok_or(PhysAllocError::RangeBeyondManaged)?;
    if end_idx > bits.len() {
        return Err(PhysAllocError::RangeBeyondManaged);
    }
    if frame_count > limit {
        return Err(PhysAllocError::RunTooLong);
    }
    if bitmap::is_range_allocated(&bits, start_idx, frame_count) != Some(true) {
        return Err(PhysAllocError::DoubleFree);
    }
    Ok(start_idx)
}

/// Free the run of `frame_count` frames at `phys_addr`: refused unless it is
/// all in use, kept whole when the quarantine meets any of it, else cleared.
/// `zero` asks the release of a kept run to zero it before its free.
pub(crate) fn free_run(
    state: &mut AllocatorState,
    phys_addr: u64,
    frame_count: usize,
    zero: bool,
) -> FreeReport {
    if frame_count == 0 {
        return FreeReport::Freed;
    }
    let start_idx = match run_of(state, phys_addr, frame_count, usize::MAX) {
        Ok(i) => i,
        Err(e) => return FreeReport::Refused(e),
    };
    // A device may still read part of it: the whole run stays allocated,
    // its free recorded for the release of a lend to make.
    let f = Swallowed { start: phys_addr, frames: frame_count as u64, run: true, zero };
    if super::super::quarantine::swallow(f) {
        return FreeReport::Kept;
    }
    let Some(mut bits) = state.bits() else {
        return FreeReport::Refused(PhysAllocError::NotInitialized);
    };
    if !bitmap::clear_bit_range(&mut bits, start_idx, frame_count) {
        return FreeReport::Refused(PhysAllocError::RangeBeyondManaged);
    }
    FreeReport::Freed
}
