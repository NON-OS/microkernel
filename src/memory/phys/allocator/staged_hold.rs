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
//! The two steps of the allocator only a run of the stage books takes (ADR
//! 0004, alloc page, items 3 and 5), generic over the lock so the host runs
//! them: the claim from a promise, the promise not counted twice, and the
//! free of a run its owner zeroed whole.

use super::super::error::{PhysAllocError, PhysAllocResult};
use super::free_run::{free_run, FreeReport};
use super::hold::Hold;
use super::keeping::{claim_beyond, RUN_MAX};

/// `claim_keeping` of a run whose `pages` frames its caller holds promised,
/// not counted twice: `keep` stays free once beyond the other promises (ADR
/// 0004, alloc page, item 3). The caller gives its promise back after.
pub(crate) fn claim_promised(h: &mut impl Hold, pages: usize, keep: usize) -> PhysAllocResult<u64> {
    claim_beyond(h, pages, keep, pages)
}

/// Free a run its owner zeroed whole, a unit at a time with the lock let go
/// (the stage books, ADR 0004, teardown page): one hold that checks it as
/// `free_contiguous` does and clears at most `RUN_MAX` bits, zeroing nothing.
/// A run the quarantine keeps is zeroed whole again when its hold ends,
/// since a device may have written it.
pub(crate) fn free_zeroed_reported(h: &mut impl Hold, phys_addr: u64, frames: usize) -> FreeReport {
    if frames > RUN_MAX {
        return FreeReport::Refused(PhysAllocError::RunTooLong);
    }
    h.hold(|s| free_run(s, phys_addr, frames, true))
}
