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

//! Starting the core. It is launched with no word, and its endpoint looked
//! for. A core with no profile yet exits before it listens (it reads its
//! name from a stdin it has not got). A core that has not listened after
//! LOOK_MS is asked for again (start_probe.rs): a busy answer says its run
//! is still going, a slow first start, and it is waited for; an answer of 0
//! says it ended, so the person is asked for a name (start_name.rs) when it
//! had none, and it is started again when it had one. A busy launch is
//! asked again; the endpoint is looked for all along, and used whenever it
//! answers. A channel lost once up starts it all again (start_lost.rs), and
//! a core the window stopped on is started again later (start_again.rs).

use alloc::string::String;

use super::screen::INSTALL_MS;

pub use super::start_phase::{
    look_gap, Phase, Step, DID_NOT_START, EACCES, EBUSY, EVERY_MS, LOOK_MS, MAX_STARTS, WAIT_MS,
};

#[derive(Debug)]
pub struct Start {
    pub phase: Phase,
    pub(super) last: i64,
    /// Launched again after a lost channel: the core has its profile, so a
    /// core that does not listen is stopped on, not asked a name.
    pub(super) again: bool,
    /// Channels lost in a row with no frame from the core between them.
    pub(super) losses: u8,
    /// The word the run going was started with, asked again by a probe.
    pub(super) word: Option<String>,
    /// The launch asked is a look that ran out, asking whether the run goes on.
    pub(super) probe: bool,
    /// Launches answered 0 since the name was given or the channel lost.
    pub(super) starts: u8,
    /// When the last launch answered 0.
    pub(super) started: i64,
    /// Every launch so far answered busy before any run: init installs the
    /// core's listing first (screen.rs).
    pub installing: bool,
    /// When the first busy answer of the install came, while it lasts.
    pub(super) install_since: Option<i64>,
    /// The install has gone on past INSTALL_MS (screen.rs).
    pub install_long: bool,
    /// When the window stopped on the core, from the tick after (start_again.rs).
    pub(super) stopped_at: Option<i64>,
    /// Tries of its own since the endpoint last answered or the person asked.
    pub(super) tries: u8,
    /// The last launch was refused by setup's choice (EACCES).
    pub setup_refuses: bool,
    /// Whether this start keeps setup's answers, so setup will not ask again.
    pub keeps: bool,
    /// When the core's endpoint was last looked for, and how many looks
    /// since the last launch: each waits longer (look_gap).
    pub(super) looked: i64,
    pub(super) looks: u8,
}

impl Start {
    pub fn new() -> Self {
        Start {
            phase: Phase::Launch(None),
            last: i64::MIN,
            again: false,
            losses: 0,
            word: None,
            probe: false,
            starts: 0,
            started: 0,
            installing: false,
            install_since: None,
            install_long: false,
            stopped_at: None,
            tries: 0,
            setup_refuses: false,
            keeps: false,
            looked: i64::MIN,
            looks: 0,
        }
    }

    /// The step at `now`: at most one every EVERY_MS.
    pub fn tick(&mut self, now: i64) -> Step {
        self.again_by_itself(now);
        if matches!(self.phase, Phase::Up | Phase::Stopped(_))
            || now.saturating_sub(self.last) < EVERY_MS
        {
            return Step { launch: None, look: false };
        }
        self.last = now;
        self.install_long = self.install_since.is_some_and(|t| now.saturating_sub(t) >= INSTALL_MS);
        self.ran_out(now);
        let launch = if let Phase::Launch(w) = &self.phase { Some(w.clone()) } else { None };
        // The endpoint is looked for less often the longer it stays away.
        let look = now.saturating_sub(self.looked) >= look_gap(self.looks);
        if look {
            (self.looked, self.looks) = (now, self.looks.saturating_add(1));
        }
        Step { launch, look }
    }

    /// MkAppLaunch answered `rc` at `now`.
    pub fn launched(&mut self, rc: i64, now: i64) {
        let Phase::Launch(w) = &self.phase else { return };
        let (named, word) = (w.is_some() || self.again, w.clone());
        // A busy answer leaves the probe asking; any other ends it.
        self.note_install(rc);
        self.install_since = self.installing.then(|| self.install_since.unwrap_or(now));
        self.install_long &= self.installing;
        self.setup_refuses = rc == EACCES;
        let probe = rc != EBUSY && core::mem::take(&mut self.probe);
        self.phase = match rc {
            EBUSY => return,
            EACCES if self.keeps => Phase::Stopped(super::says::NOT_ALLOWED_KEPT),
            EACCES => Phase::Stopped(super::says::NOT_ALLOWED),
            0 if probe && !named => Phase::Ask,
            0 => {
                (self.word, self.started) = (word, now);
                (self.looked, self.looks) = (i64::MIN, 0);
                self.starts = self.starts.saturating_add(1);
                Phase::Look { since: now, named }
            }
            _ => Phase::Stopped(super::says::NOT_SET_UP),
        };
    }

    /// The endpoint answered.
    pub fn found(&mut self) {
        (self.installing, self.tries) = (false, 0);
        self.phase = Phase::Up;
    }
}

impl Default for Start {
    fn default() -> Self {
        Start::new()
    }
}
