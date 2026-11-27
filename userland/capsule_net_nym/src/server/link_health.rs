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


//! When to dial a gateway again, and when to stop.
//!
//! Losing a link used to reset the backoff, as for a connection that worked
//! and then went away. A gateway that takes the registration and then
//! refuses whatever is sealed under the key it derived (a key mismatch: a
//! different protocol version, a key it no longer holds) breaks that rule:
//! every link is lost at its first sealed send. The capsule then dialled
//! again on the next idle tick, about every 400 ms, forever, each pass a TCP
//! connect, a WebSocket upgrade and an X25519 registration.
//!
//! A link counts as having worked only once it has proven itself: something
//! sealed under our keys came back through it (an acknowledgement or a reply
//! that opened), or it stayed up for `PROVEN_MS`. Losing one that never
//! proved itself is a failure like a refused dial, so the wait keeps growing;
//! after `MAX_UNPROVEN` in a row the mixnet is unavailable for `COOLDOWN_MS`,
//! and nothing is dialled. One link is tried after that, and a further failure
//! is unavailable again at once. Clients meanwhile get E_NO_GATEWAY, as for
//! any time without a link: nothing is sent, nothing is queued for later.
//!
//! A gateway that cannot open what we seal need not close the link: the
//! reference gateway answers each such frame with a clear-text error and
//! reads on. Every send then drew another error, cover traffic included, and
//! the link was never lost, so nothing above ever ran. A clear-text error is
//! a refusal of what we sent: `MAX_REFUSALS_UNPROVEN` of them on a link that
//! has carried nothing back, or `MAX_REFUSALS` in a row on one that has, and
//! the link is dropped and counted as above.
//!
//! Pure: the clock is passed in, so the rules run on the host.

/// Ceiling on the wait between dials, in idle ticks.
pub const MAX_BACKOFF: usize = 64;
/// How long a link must stay up to count as having worked without traffic.
pub const PROVEN_MS: i64 = 60_000;
/// Failed links in a row before the mixnet is declared unavailable.
pub const MAX_UNPROVEN: u32 = 5;
/// How long the mixnet stays unavailable before one more link is tried.
pub const COOLDOWN_MS: i64 = 300_000;
/// Gateway errors that drop a link that has carried nothing back.
pub const MAX_REFUSALS_UNPROVEN: u32 = 3;
/// Gateway errors in a row, with nothing carried back between, that drop a
/// link that had worked.
pub const MAX_REFUSALS: u32 = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    /// No link; dialling when the wait allows.
    Dialling,
    /// A link is bound, since `since` ms, proven or not yet, with the
    /// gateway errors since it last carried something back.
    Linked { since: i64, proven: bool, refusals: u32 },
    /// Refusing to dial until `until`.
    Unavailable { until: i64 },
}

/// What `lost` decided, for the line the capsule prints.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lost {
    /// A link that had worked: dial again at once.
    Worked,
    /// A link that never proved itself, `failures` in a row.
    Unproven { failures: u32 },
    /// That was one too many: unavailable until the cooldown ends.
    Unavailable { until: i64 },
}

#[derive(Debug)]
pub struct LinkHealth {
    state: State,
    /// Idle ticks still to sit out before the next dial.
    skip: usize,
    /// How many ticks the next failure will wait, doubling each time.
    backoff: usize,
    /// Links lost, or dials refused, in a row without one that worked.
    failures: u32,
}

impl Default for LinkHealth {
    fn default() -> Self {
        Self::new()
    }
}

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

    /// A dial refused before a link was up.
    pub fn refused(&mut self, now: i64) -> Option<i64> {
        self.fail(now)
    }

    /// A dial reached a registered link.
    pub fn linked(&mut self, now: i64) {
        self.state = State::Linked { since: now, proven: false, refusals: 0 };
    }

    /// Something sealed under our keys came back through the link.
    pub fn proven(&mut self) {
        if let State::Linked { since, .. } = self.state {
            self.state = State::Linked { since, proven: true, refusals: 0 };
        }
    }

    /// The gateway answered in the clear with an error: it refused something
    /// we sent. Returns whether the link should now be dropped; the caller
    /// drops it, and `lost` counts it.
    pub fn refused_send(&mut self) -> bool {
        let State::Linked { since, proven, refusals } = self.state else {
            return false;
        };
        let refusals = refusals.saturating_add(1);
        self.state = State::Linked { since, proven, refusals };
        refusals >= if proven { MAX_REFUSALS } else { MAX_REFUSALS_UNPROVEN }
    }

    /// The bound link went away.
    pub fn lost(&mut self, now: i64) -> Lost {
        let worked = match self.state {
            // A link dropped for refusing us did not work, however long it
            // stayed up.
            State::Linked { since, proven, refusals } => {
                let refused = refusals >= if proven { MAX_REFUSALS } else { MAX_REFUSALS_UNPROVEN };
                !refused && (proven || now - since >= PROVEN_MS)
            }
            // Lost twice for one link: the second says nothing new.
            _ => return Lost::Unproven { failures: self.failures },
        };
        if worked {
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

    /// One more failure: wait longer, or give up for the cooldown.
    fn fail(&mut self, now: i64) -> Option<i64> {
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
