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

//! The frames of a staged run (ADR 0004, alloc page, items 2, 3 and 5):
//! promised at the claim of step 8, claimed from that promise with
//! `FRAME_RESERVE` kept once beyond every other promise, and freed after the
//! books zeroed it a unit at a time, with no zeroing of its own under the
//! lock.

use super::super::constants::PAGE_SIZE_U64;
use super::super::error::PhysAllocResult;
use super::super::types::Frame;
use super::free_run::FreeReport;
use super::stretched::{Locked, PhysPromise};
use super::zeroing::zero_frame;
use crate::memory::layout::DIRECTMAP_SIZE;

fn reserve() -> usize {
    usize::try_from(crate::elf::loader::FRAME_RESERVE).unwrap_or(usize::MAX)
}

/// `pages` frames promised to one staged run, `FRAME_RESERVE` left free
/// beyond every promise; `None` refuses. Given back when dropped.
pub(crate) fn phys_promise_run(pages: usize) -> Option<PhysPromise> {
    PhysPromise::new(pages, reserve())
}

/// Claim from the top a run of `pages` frames its caller holds promised by
/// `phys_promise_run`, the promise not counted twice (keeping.rs); the
/// caller drops the promise after. `OutOfMemory` past the reserve or with
/// no run, as `phys_alloc_contiguous_keeping`.
pub(crate) fn phys_claim_promised(pages: usize) -> PhysAllocResult<u64> {
    super::staged_hold::claim_promised(&mut Locked, pages, reserve())
}

/// Free a run its owner zeroed whole, in one hold (reported.rs): `Freed`,
/// `Kept` by the quarantine, which zeroes it again when its hold ends, or
/// `Refused`.
pub(crate) fn phys_free_zeroed_reported(phys_addr: u64, frames: usize) -> FreeReport {
    super::staged_hold::free_zeroed_reported(&mut Locked, phys_addr, frames)
}

/// Zero `pages` frames from `start`, a unit of a run the stage books own,
/// through the zeroing of the allocator; false, nothing written, for a range
/// not page aligned or not wholly inside the directmap, where `zero_frame`
/// would leave a frame as it was.
pub(crate) fn phys_zero_held(start: u64, pages: usize) -> bool {
    let len = u64::try_from(pages).ok().and_then(|p| p.checked_mul(PAGE_SIZE_U64));
    let end = len.and_then(|l| start.checked_add(l));
    if !start.is_multiple_of(PAGE_SIZE_U64) || end.is_none_or(|e| e > DIRECTMAP_SIZE) {
        return false;
    }
    let mut at = start;
    while end.is_some_and(|e| at < e) {
        zero_frame(Frame::new(at));
        at = at.saturating_add(PAGE_SIZE_U64);
    }
    true
}
