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

//! A core the window stopped on is not given up on for good: it is started
//! again by itself after a wait that doubles with each try, from AGAIN_MS
//! to AGAIN_MAX_MS, and at once when the person asks. The tries count from
//! none once the endpoint answers or the person asks.

use alloc::format;
use alloc::string::String;

use super::start::{Phase, Start};

/// The wait before the first try of its own, after the window stopped.
pub const AGAIN_MS: i64 = 30_000;
/// The longest wait between two tries of its own.
pub const AGAIN_MAX_MS: i64 = 15 * 60_000;

/// The wait before try `tries` (from 0) of its own.
pub fn wait(tries: u8) -> i64 {
    AGAIN_MS.saturating_mul(1 << tries.min(10)).min(AGAIN_MAX_MS)
}

impl Start {
    /// The wait for the next try of its own: short while setup refuses, as
    /// that answer comes at once with nothing installed behind it.
    fn wait_now(&self) -> i64 {
        match self.setup_refuses {
            true => super::start::SETUP_EVERY_MS,
            false => wait(self.tries),
        }
    }
}

impl Start {
    /// Stopped at `now`: the time it stopped is kept from its first tick, and
    /// once the wait for this try is over the core is started again. True
    /// when it was.
    pub(super) fn again_by_itself(&mut self, now: i64) -> bool {
        if !matches!(self.phase, Phase::Stopped(_)) {
            return false;
        }
        let since = *self.stopped_at.get_or_insert(now);
        if now.saturating_sub(since) < self.wait_now() {
            return false;
        }
        self.tries = self.tries.saturating_add(1);
        self.launch_again();
        true
    }

    /// How long until the next try of its own, while stopped.
    pub fn again_in(&self, now: i64) -> Option<i64> {
        let Phase::Stopped(_) = self.phase else { return None };
        let since = self.stopped_at.unwrap_or(now);
        Some((since + self.wait_now() - now).max(0))
    }

    /// The person asked to start a stopped core: started at the next tick,
    /// its own tries counted from none. False when it had not stopped.
    pub fn restart(&mut self) -> bool {
        if !matches!(self.phase, Phase::Stopped(_)) {
            return false;
        }
        self.tries = 0;
        self.launch_again();
        true
    }

    /// Back to a launch, with the word it had, starts and losses from none.
    fn launch_again(&mut self) {
        (self.losses, self.starts, self.probe, self.last) = (0, 0, false, i64::MIN);
        self.stopped_at = None;
        self.phase = Phase::Launch(self.word.clone());
    }
}

/// What the stopped pane says about the next try of its own, `secs` away.
pub fn again_words(secs: i64) -> String {
    match secs {
        ..=0 => String::from("trying again now"),
        1..=90 => format!("trying again by itself in {secs} s"),
        _ => format!("trying again by itself in {} min", (secs + 59) / 60),
    }
}
