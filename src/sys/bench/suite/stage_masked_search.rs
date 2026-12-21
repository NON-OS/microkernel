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

//! The rows of the stage table that hold the lock of the allocator: the
//! claim of a run, the free of a run the books zeroed, and the longest hold
//! of a search (`stage_masked.rs`). Each sizes itself to the guest: the run
//! is a quarter of the free frames, at most `RUN_MAX` and at least 4 096
//! frames, and a hold of the search reads at most `SCAN_WORDS` words,
//! whatever the size of the map. The search is timed over a map with no
//! free run of that size, made here by claiming such runs from the top and
//! giving back all of each but its lowest frame, so a failed search reads
//! the whole map, a hold at a time, and the longest hold is the figure. The
//! wait of a page fault on another CPU behind that searcher is timed after
//! the other CPUs start (`stage_fault_wait.rs`). The frames claimed were
//! free, are zeroed before the free that trusts it, and all go back. A row
//! with no figure, the rate unknown or a run found, says `uncalibrated`.

use super::stage_masked::{judge, nanos, verdict, P99};
use super::stage_masked_map::{claim, fragment, give_back, restore, run_frames};
use crate::arch::read_time_counter;
use crate::memory::phys::allocator::{
    phys_claim_timed, phys_free_contiguous_reported, phys_free_zeroed_reported, phys_managed_range,
    phys_zero_held, FreeReport, SCAN_WORDS,
};
use crate::sys::bench::measure::Sample;
use crate::sys::serial::Line;

pub(super) const RUNS: usize = 16;

/// The free of a run as the books make it: zeroed through the allocator a
/// unit at a time, untimed, then the reported free, timed, which zeroes
/// nothing. None, the run freed by the free that zeroes, if it was not.
fn zeroed_free(addr: u64, frames: usize) -> Option<u64> {
    if !phys_zero_held(addr, frames) {
        let _ = phys_free_contiguous_reported(addr, frames);
        return None;
    }
    let start = read_time_counter();
    let report = phys_free_zeroed_reported(addr, frames);
    let ticks = read_time_counter().saturating_sub(start);
    (report == FreeReport::Freed).then_some(ticks)
}

pub(super) fn run(hz: u64) {
    let run = run_frames();
    let (start, end) = phys_managed_range();
    let words = (end.saturating_sub(start) / 4_096 / 64).max(1);
    let mut l = Line::new();
    l.str(b"[BENCH] stage_masked size run_frames=").dec(run as u64).str(b" map_words=").dec(words);
    l.str(b" scan_words=").dec(SCAN_WORDS as u64).end();
    // The claim finds its run in the first stretch from the top: one hold
    // of the search and the claim, 16 + 8; the free clears its words, 4.
    let (mut claim_ticks, mut free_ticks) = ([0u64; RUNS], [0u64; RUNS]);
    for (c, f) in claim_ticks.iter_mut().zip(free_ticks.iter_mut()) {
        let start = read_time_counter();
        let Some(addr) = claim(run) else { return verdict(b"stage_claim", P99, None, 24) };
        *c = read_time_counter().saturating_sub(start);
        let Some(ticks) = zeroed_free(addr, run) else {
            return verdict(b"stage_free", P99, None, 4);
        };
        *f = ticks;
    }
    judge(b"stage_claim", &Sample::from_runs(&mut claim_ticks), 24, hz);
    judge(b"stage_free", &Sample::from_runs(&mut free_ticks), 4, hz);
    let kept = fragment(run);
    let (mut longest, mut found) = (0u64, false);
    for _ in 0..RUNS {
        let (claimed, ticks, _) = phys_claim_timed(run);
        if let Ok(addr) = claimed {
            found = true;
            give_back(addr, run);
        }
        longest = longest.max(ticks);
    }
    // A search that found a run read only part of the map: no figure.
    verdict(b"stage_search_hold", b"max_ns", nanos(longest, hz).filter(|_| !found), 16);
    restore(&kept);
}
