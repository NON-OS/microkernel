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

//! A run claimed from the top with a reserve kept beyond every promise
//! (promise_rule.rs), the reserve checked in the hold that sets the bits
//! (ADR 0004, alloc page, items 3 and 4). The search reads the map a word
//! at a time in stretches of `SCAN_WORDS` words, one hold each, and the
//! candidate is checked again in the hold that claims it
//! (keeping_claim.rs); every hold that does not end the call is followed by
//! `between`, with the lock let go: a frame taken meanwhile, or a hold of
//! the quarantine, moves the search on below the highest such frame, at
//! most `RETRIES` times. A run is at most `RUN_MAX` frames, so the claim
//! hold and the free hold of a run stay bounded.

use super::super::bitmap::{self, Cursor, Scan};
use super::super::error::{PhysAllocError, PhysAllocResult};
use super::super::types::AllocatorState;
use super::hold::Hold;
use super::keeping_claim::{claim, Claim};
use super::promise_rule::admits;

/// Words of the map one hold of a search reads: 262 144 frames.
pub(crate) const SCAN_WORDS: usize = 4_096;
/// Times a search goes on below a candidate it could not claim.
pub(crate) const RETRIES: u32 = 4;
/// Frames of one run at most: 1 024 words of the map, 256 MiB, the largest
/// image a stage holds (ADR 0004, bounds page).
pub(crate) const RUN_MAX: usize = 65_536;

enum Step {
    Found(usize),
    More(Cursor),
    Refused(PhysAllocError),
}

/// Claim `pages` frames in a row, highest first, leaving `reserve + keep`
/// free beyond every promise; the address of the first frame, or the refusal: `ZeroFrameCount`,
/// `RunTooLong` past `RUN_MAX`, else `OutOfMemory` for a reserve the claim
/// would break, no run, or a search moved on too often.
pub(crate) fn claim_keeping(
    h: &mut impl Hold,
    pages: usize,
    reserve: usize,
    keep: usize,
) -> PhysAllocResult<u64> {
    let floor = reserve.checked_add(keep).ok_or(PhysAllocError::OutOfMemory)?;
    claim_beyond(h, pages, floor, 0)
}

/// `claim_keeping` with `floor` frames kept free beyond the promises of
/// others, `own` of the promised frames being those of the caller.
pub(super) fn claim_beyond(
    h: &mut impl Hold,
    pages: usize,
    floor: usize,
    own: usize,
) -> PhysAllocResult<u64> {
    if pages == 0 {
        return Err(PhysAllocError::ZeroFrameCount);
    }
    if pages > RUN_MAX {
        return Err(PhysAllocError::RunTooLong);
    }
    // The promises of others; a count below `own` refuses every claim.
    let others = |p: usize| p.checked_sub(own).unwrap_or(usize::MAX);
    let (mut at, mut holds, mut misses) = (None, 0u32, 0u32);
    loop {
        let idx = match h.hold_counted(|s, p| stretch(s, others(*p), pages, floor, at)) {
            Step::Found(i) => i,
            Step::Refused(e) => return Err(e),
            Step::More(c) => {
                at = Some(c);
                holds = holds.wrapping_add(1);
                h.between(holds);
                continue;
            }
        };
        holds = holds.wrapping_add(1);
        h.between(holds);
        match h.hold_counted(|s, p| claim(s, others(*p), idx, pages, floor)) {
            Claim::Taken(addr) => return Ok(addr),
            Claim::Refused(e) => return Err(e),
            Claim::Moved(top) if misses < RETRIES => {
                misses += 1;
                at = Some(Cursor::below(top));
                holds = holds.wrapping_add(1);
                h.between(holds);
            }
            Claim::Moved(_) => return Err(PhysAllocError::OutOfMemory),
        }
    }
}

/// One stretch of the search, refused at once when the reserve cannot hold.
fn stretch(
    s: &mut AllocatorState,
    promised: usize,
    pages: usize,
    floor: usize,
    at: Option<Cursor>,
) -> Step {
    let Some(bits) = s.bits() else { return Step::Refused(PhysAllocError::NotInitialized) };
    if !admits(bits.free(), promised, pages, floor) {
        return Step::Refused(PhysAllocError::OutOfMemory);
    }
    let from = at.unwrap_or(Cursor::start(bits.len()));
    match bitmap::scan_high(&bits, pages, from, SCAN_WORDS) {
        Scan::Found(i) => Step::Found(i),
        Scan::More(c) => Step::More(c),
        Scan::Done => Step::Refused(PhysAllocError::OutOfMemory),
    }
}
