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

//! The one read budget every sender that is not a launcher shares: a bucket
//! of at most `LOAD_BUDGET` bytes of store files, refilled at `LOAD_BUDGET`
//! a second, so no span of 1000 ms admits more than `LOAD_BUDGET` past what
//! the bucket held at its start; a load is charged when it starts. Keyed on no pid, so no table of senders fills
//! and none of them makes a launcher wait on more than this budget (ADR 0004,
//! rule 3).

/// Bytes of store files the bucket holds at most and refills each second.
pub const LOAD_BUDGET: u64 = 32 * 1024 * 1024;

// The bucket counts thousandths of a byte, so a refill of any number of
// milliseconds is exact and none is lost to rounding.
const FULL: u64 = LOAD_BUDGET * 1000;

pub struct LoadBudget {
    milli: u64,
    last_ms: u64,
}

impl LoadBudget {
    pub const fn new() -> Self {
        Self { milli: FULL, last_ms: 0 }
    }

    /// Advances the bucket to `now_ms` and gives the whole bytes it then holds.
    pub fn left(&mut self, now_ms: u64) -> u64 {
        self.refill(now_ms);
        self.milli / 1000
    }

    /// Advances the bucket to `now_ms` and takes `bytes` from it, or takes
    /// nothing and is false when they are not all there.
    pub fn charge(&mut self, now_ms: u64, bytes: u64) -> bool {
        self.refill(now_ms);
        match bytes.checked_mul(1000).and_then(|cost| self.milli.checked_sub(cost)) {
            Some(rest) => {
                self.milli = rest;
                true
            }
            None => false,
        }
    }

    // A clock that goes backward, or stands still, refills nothing.
    fn refill(&mut self, now_ms: u64) {
        let Some(elapsed) = now_ms.checked_sub(self.last_ms).filter(|&ms| ms > 0) else {
            return;
        };
        let earned = elapsed.checked_mul(LOAD_BUDGET).unwrap_or(FULL);
        self.milli = self.milli.checked_add(earned).map_or(FULL, |m| m.min(FULL));
        self.last_ms = now_ms;
    }
}
