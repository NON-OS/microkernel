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

//! Dialling: when a tick may dial, and what a failure costs.

use super::{LinkHealth, State, COOLDOWN_MS, MAX_BACKOFF, MAX_UNPROVEN};

impl LinkHealth {
    pub const fn new() -> Self {
        Self { state: State::Dialling, skip: 0, backoff: 1, failures: 0 }
    }

    pub fn state(&self) -> State {
        self.state
    }

    /// Whether this idle tick may dial. Spends one tick of any wait, and
    /// ends an unavailable spell whose cooldown has passed.
    pub fn may_dial(&mut self, now: i64) -> bool {
        match self.state {
            State::Linked { .. } => false,
            State::Unavailable { until } if now < until => false,
            State::Unavailable { .. } => {
                // One more link is tried; `failures` stays at the limit, so
                // a failure here is unavailable again at once.
                self.state = State::Dialling;
                self.skip = 0;
                true
            }
            State::Dialling if self.skip > 0 => {
                self.skip -= 1;
                false
            }
            State::Dialling => true,
        }
    }

    /// The lease came back after it was lost. Every dial failed while it was
    /// gone, through no fault of a gateway, so the count and any cooldown it
    /// began are cleared and the next tick dials. A bound link is kept.
    pub fn network_back(&mut self) {
        if matches!(self.state, State::Linked { .. }) {
            return;
        }
        *self = Self::new();
    }

    /// A dial refused before a link was up. Returns the end of an
    /// unavailable spell it began.
    pub fn refused(&mut self, now: i64) -> Option<i64> {
        self.fail(now)
    }

    /// One more failure: wait longer, or give up for the cooldown.
    pub(super) fn fail(&mut self, now: i64) -> Option<i64> {
        self.failures = self.failures.saturating_add(1);
        if self.failures >= MAX_UNPROVEN {
            let until = now + COOLDOWN_MS;
            self.state = State::Unavailable { until };
            self.failures = MAX_UNPROVEN;
            self.backoff = MAX_BACKOFF;
            return Some(until);
        }
        self.state = State::Dialling;
        self.skip = self.backoff;
        self.backoff = (self.backoff * 2).min(MAX_BACKOFF);
        None
    }
}
