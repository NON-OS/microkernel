// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! Milliseconds for the ledger from the cycle counter, its rate taken once
//! against a 2 ms firmware stall when the screen comes up. Before that, and
//! on a counter that did not move, there is no time to give.

use core::sync::atomic::{AtomicU64, Ordering};

use super::passed::Passed;
use crate::arch::cpu::cycles;

static START: AtomicU64 = AtomicU64::new(0);
static PER_MS: AtomicU64 = AtomicU64::new(0);

/// The calibration stall, in microseconds.
const STALL_US: usize = 2_000;

/// Take the counter rate across `stall`, which waits the microseconds it
/// is given, and start the clock.
pub fn calibrate(stall: impl FnOnce(usize)) {
    let a = cycles();
    stall(STALL_US);
    let b = cycles();
    PER_MS.store(b.wrapping_sub(a) / (STALL_US as u64 / 1000), Ordering::Relaxed);
    START.store(b, Ordering::Relaxed);
}

/// The counter now, for `since`.
pub fn mark() -> u64 {
    cycles()
}

/// Milliseconds from counter value `from` to now.
pub fn since(from: u64) -> Option<u32> {
    let ms = cycles().wrapping_sub(from).checked_div(PER_MS.load(Ordering::Relaxed))?;
    Some(ms.min(u32::MAX as u64) as u32)
}

/// Milliseconds since the clock started.
pub fn elapsed() -> Option<u32> {
    since(START.load(Ordering::Relaxed))
}

/// The time a loop takes, for what it counts down.
pub struct Watch {
    from: u64,
    passed: Passed,
}

impl Watch {
    pub fn start() -> Self {
        Self { from: mark(), passed: Passed::default() }
    }

    /// Milliseconds since the last call, or since the start. `waited`: those
    /// the caller stalled meanwhile.
    pub fn more(&mut self, waited: u32) -> u32 {
        self.passed.more(since(self.from), waited)
    }
}
