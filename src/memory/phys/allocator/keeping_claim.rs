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

//! The hold that claims a candidate run of the search (keeping.rs): the
//! run checked again, still free and met by no hold of the quarantine, and
//! the reserve beyond every promise checked again, before any bit of it is
//! set. A run off the map is refused by `set_bit_range` with no bit
//! changed.

use super::super::bitmap;
use super::super::constants::PAGE_SIZE_U64;
use super::super::error::PhysAllocError;
use super::super::quarantine::held_top;
use super::super::types::AllocatorState;
use super::promise_rule::admits;

pub(super) enum Claim {
    Taken(u64),
    /// The run is not free now: the search goes on below this frame, the
    /// highest of the run in use or held.
    Moved(usize),
    Refused(PhysAllocError),
}

/// The candidate at `idx` checked again and claimed, in one hold.
pub(super) fn claim(
    s: &mut AllocatorState,
    promised: usize,
    idx: usize,
    pages: usize,
    floor: usize,
) -> Claim {
    let start = s.frame_start;
    let Some(mut bits) = s.bits() else { return Claim::Refused(PhysAllocError::NotInitialized) };
    if let Some(top) = bitmap::top_used(&bits, idx, pages) {
        return Claim::Moved(top);
    }
    let addr = (idx as u64).checked_mul(PAGE_SIZE_U64).and_then(|o| start.checked_add(o));
    let Some(addr) = addr else { return Claim::Refused(PhysAllocError::RangeBeyondManaged) };
    if let Some(byte) = held_top(addr, (pages as u64).saturating_mul(PAGE_SIZE_U64)) {
        let off = byte.saturating_sub(addr) / PAGE_SIZE_U64;
        return Claim::Moved(idx.saturating_add(off as usize));
    }
    if !admits(bits.free(), promised, pages, floor) {
        return Claim::Refused(PhysAllocError::OutOfMemory);
    }
    if !bitmap::set_bit_range(&mut bits, idx, pages) {
        return Claim::Refused(PhysAllocError::RangeBeyondManaged);
    }
    Claim::Taken(addr)
}
