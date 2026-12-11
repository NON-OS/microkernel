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

//! How often a console confirmation code may be asked for, pure. Two
//! codes use it: a send consent (send_consent) and a capability grant
//! for an app built here (dev_grants).
//!
//! Each ask arms a fresh six-digit code and allows one guess at it, so
//! without a limit a capsule able to ask and answer could loop the two and
//! confirm its own request in about a million tries, with nobody at the
//! machine. Two limits close that:
//!
//! - After a wrong answer the next ask waits, 1 s after the first and twice
//!   as long after each further one, up to an hour. Only a confirmation
//!   clears it.
//! - A boot allows `OPEN_ASKS_PER_BOOT` asks that have not ended in a
//!   confirmation. A confirmation gives its ask back, so a person who
//!   confirms many requests is never stopped; a loop of wrong guesses is.
//!
//! A caller therefore gets at most `OPEN_ASKS_PER_BOOT` guesses a boot, a
//! chance of at most 64 in a million to find a code, and the 63 waits
//! between them add up to about 52 hours: 4095 s for the twelve that
//! double, then an hour each. Each user keeps its own `Throttle`, so a loop
//! against one code does not slow the other.
//! kernel_proofs::send_consent holds this.

/// The wait after the first wrong answer, in milliseconds.
pub(crate) const FIRST_WAIT_MS: u64 = 1_000;
/// The longest wait between asks, in milliseconds: one hour.
pub(crate) const LONGEST_WAIT_MS: u64 = 3_600_000;
/// Asks a boot may hold that have not ended in a confirmation.
pub(crate) const OPEN_ASKS_PER_BOOT: u32 = 64;

/// Why an ask is refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Refused {
    /// An answer was wrong; no ask before `until_ms`.
    Wait { until_ms: u64 },
    /// This boot asks without a confirmation are spent.
    Spent,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Throttle {
    open_asks: u32,
    failures: u32,
    not_before_ms: u64,
}

/// The wait after `failures` wrong answers in a row.
pub(crate) const fn wait_after(failures: u32) -> u64 {
    if failures == 0 {
        return 0;
    }
    let shift = failures - 1;
    // 1 s << 12 is past the hour, and a wider shift would overflow.
    if shift >= 12 {
        return LONGEST_WAIT_MS;
    }
    let wait = FIRST_WAIT_MS << shift;
    if wait > LONGEST_WAIT_MS {
        LONGEST_WAIT_MS
    } else {
        wait
    }
}

impl Throttle {
    pub(crate) const fn new() -> Self {
        Self { open_asks: 0, failures: 0, not_before_ms: 0 }
    }

    /// May an ask be armed at `now_ms`? Counts it when it may.
    pub(crate) fn admit(&mut self, now_ms: u64) -> Result<(), Refused> {
        if self.open_asks >= OPEN_ASKS_PER_BOOT {
            return Err(Refused::Spent);
        }
        if now_ms < self.not_before_ms {
            return Err(Refused::Wait { until_ms: self.not_before_ms });
        }
        self.open_asks += 1;
        Ok(())
    }

    /// A wrong answer at `now_ms`: the next ask waits longer.
    pub(crate) fn failed(&mut self, now_ms: u64) {
        self.failures = self.failures.saturating_add(1);
        self.not_before_ms = now_ms.saturating_add(wait_after(self.failures));
    }

    /// A confirmation: its ask is given back and the wait cleared.
    pub(crate) fn approved(&mut self) {
        self.open_asks = self.open_asks.saturating_sub(1);
        self.failures = 0;
        self.not_before_ms = 0;
    }
}

impl Default for Throttle {
    fn default() -> Self {
        Self::new()
    }
}
