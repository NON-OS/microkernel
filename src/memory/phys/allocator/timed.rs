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

//! The search of a claim with each hold of the lock timed, for the boot
//! benchmark of the masked stretches (ADR 0004, C3 of the fourth review):
//! the same `claim_keeping` the kernel runs, through a hold that reads the
//! counter around the lock and keeps the longest, so the benchmark holds
//! one hold to its row, not a mean over the map, and counts the holds, so
//! it knows how many of them a yield lets through.

use super::super::error::PhysAllocResult;
use super::super::types::AllocatorState;
use super::api::{locked, locked_counted};
use super::hold::Hold;
use super::stretched::Locked;
use crate::arch::read_time_counter;

/// The hold of the kernel, the counter read around each one.
struct Timed {
    longest: u64,
    holds: u64,
}

impl Timed {
    fn around<R>(&mut self, f: impl FnOnce() -> R) -> R {
        let start = read_time_counter();
        let answer = f();
        self.longest = self.longest.max(read_time_counter().saturating_sub(start));
        self.holds = self.holds.saturating_add(1);
        answer
    }
}

impl Hold for Timed {
    fn hold<R>(&mut self, f: impl FnOnce(&mut AllocatorState) -> R) -> R {
        self.around(|| locked(f))
    }

    fn hold_counted<R>(&mut self, f: impl FnOnce(&mut AllocatorState, &mut usize) -> R) -> R {
        self.around(|| locked_counted(f))
    }

    fn between(&mut self, stretch: u32) {
        Locked.between(stretch);
    }
}

/// `phys_alloc_contiguous_keeping` of `pages` frames from the top, the
/// counter ticks of its longest hold of the lock, and its holds.
pub(crate) fn phys_claim_timed(pages: usize) -> (PhysAllocResult<u64>, u64, u64) {
    let reserve = usize::try_from(crate::elf::loader::FRAME_RESERVE).unwrap_or(usize::MAX);
    let mut timed = Timed { longest: 0, holds: 0 };
    let claimed = super::keeping::claim_keeping(&mut timed, pages, reserve, 0);
    (claimed, timed.longest, timed.holds)
}
