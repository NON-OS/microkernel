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

//! A bound link: what proves it, what refuses it, and what losing it costs.

use super::{LinkHealth, Lost, State, MAX_REFUSALS, MAX_REFUSALS_UNPROVEN, PROVEN_MS};

/// Errors that drop a link, by whether it has carried anything back.
fn limit(proven: bool) -> u32 {
    if proven {
        MAX_REFUSALS
    } else {
        MAX_REFUSALS_UNPROVEN
    }
}

impl LinkHealth {
    /// A dial reached a registered link.
    pub fn linked(&mut self, now: i64) {
        self.state = State::Linked { since: now, proven: false, refusals: 0 };
    }

    /// Something sealed under the keys of the client came back through the link.
    pub fn proven(&mut self) {
        if let State::Linked { since, .. } = self.state {
            self.state = State::Linked { since, proven: true, refusals: 0 };
        }
    }

    /// The gateway answered in the clear with an error. Returns whether the
    /// link should now be dropped; the caller drops it, and `lost` counts it.
    pub fn refused_send(&mut self) -> bool {
        let State::Linked { since, proven, refusals } = self.state else {
            return false;
        };
        let refusals = refusals.saturating_add(1);
        self.state = State::Linked { since, proven, refusals };
        refusals >= limit(proven)
    }

    /// The bound link went away.
    pub fn lost(&mut self, now: i64) -> Lost {
        let State::Linked { since, proven, refusals } = self.state else {
            // Lost twice for one link: the second says nothing new.
            return Lost::Unproven { failures: self.failures };
        };
        // A link dropped for refusing us did not work, however long it was up.
        if refusals < limit(proven) && (proven || now - since >= PROVEN_MS) {
            self.state = State::Dialling;
            self.skip = 0;
            self.backoff = 1;
            self.failures = 0;
            return Lost::Worked;
        }
        match self.fail(now) {
            Some(until) => Lost::Unavailable { until },
            None => Lost::Unproven { failures: self.failures },
        }
    }
}
