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

//! The map the benchmark of the stage table searches: runs of a quarter of
//! the free frames claimed from the top, and a map with no free run of that
//! size, made by claiming such runs and giving back all of each but its
//! lowest frame, so a failed search reads the whole map. The frames claimed
//! were free, are never written here, and all go back.

use alloc::vec::Vec;

use crate::memory::phys::allocator::{
    phys_alloc_contiguous_keeping, phys_free_contiguous, phys_total_free_frames, RUN_MAX,
};
use crate::memory::phys::AllocFlags;

const RUN_MIN: usize = 4_096;
/// Runs claimed at most to fragment the map: 4 TiB of them.
const CUTS_MAX: usize = 65_536;

pub(super) fn claim(run: usize) -> Option<u64> {
    phys_alloc_contiguous_keeping(run, AllocFlags::HIGH, 0).ok()
}

/// Frames never written, given back as they were.
pub(super) fn give_back(addr: u64, frames: usize) -> bool {
    phys_free_contiguous(addr, frames).is_ok()
}

/// The frames of the runs the benchmark claims: a quarter of the free
/// frames, within the bounds of a run.
pub(super) fn run_frames() -> usize {
    (phys_total_free_frames() / 4).clamp(RUN_MIN, RUN_MAX)
}

/// A map with no free run of `run` frames: such runs claimed from the top,
/// all of each but its lowest frame given back. The frames kept.
pub(super) fn fragment(run: usize) -> Vec<u64> {
    let mut kept = Vec::new();
    while kept.len() < CUTS_MAX {
        let Some(addr) = claim(run) else { break };
        kept.push(addr);
        // 4096 bytes a frame: all of the run above its lowest frame goes back.
        if !addr.checked_add(4_096).is_some_and(|rest| give_back(rest, run - 1)) {
            break;
        }
    }
    kept
}

/// Give back the frames `fragment` kept.
pub(super) fn restore(kept: &[u64]) {
    for &addr in kept {
        let _ = give_back(addr, 1);
    }
}
