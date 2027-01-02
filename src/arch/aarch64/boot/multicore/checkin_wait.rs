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

//! How long the boot CPU waits for the others to check in. Pure, so the
//! proofs run it with any clock, one that stands still too.

/// How long the released CPUs have to check in. A CPU that is there takes far
/// less; one left out stays out, so a busy host under QEMU gets its share too.
pub const CHECKIN_NS: u64 = 3_000_000_000;

/// Looks in a row that read one and the same time, past which the clock has
/// stopped. A look costs a read of the counter, so this many take longer than
/// the slowest counter needs to move on many times over.
pub const STILL_LOOKS: u32 = 10_000_000;

/// One wait, from its first look at the clock.
pub struct CheckinWait {
    start: u64,
    last: u64,
    still: u32,
}

impl CheckinWait {
    pub const fn new(now: u64) -> Self {
        Self { start: now, last: now, still: 0 }
    }

    /// Whether the wait is over at `now`: the time is up, or the clock has
    /// stopped and would never say so. Once over by a stopped clock it stays
    /// over while that clock stands still.
    pub fn is_over(&mut self, now: u64) -> bool {
        if now == self.last {
            self.still = self.still.saturating_add(1);
        } else {
            (self.last, self.still) = (now, 0);
        }
        now.saturating_sub(self.start) >= CHECKIN_NS || self.still >= STILL_LOOKS
    }

    /// Whether it is over for the clock: that stands still, and no wait that
    /// goes by it would end.
    pub const fn stands_still(&self) -> bool {
        self.still >= STILL_LOOKS
    }
}
