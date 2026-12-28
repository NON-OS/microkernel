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

//! What the right pane says about the core before it is up, and the starting
//! again a person asks for once it stopped: the core installing (init places
//! its listing first, and every launch answers busy until it is placed), the
//! core starting, or the core stopped and why.

use super::start::{Phase, Start, EBUSY};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    /// Init is installing the core's listing.
    Installing,
    /// The core was started and its endpoint has not answered yet.
    Starting,
    /// Nothing more is tried until the person starts it again; why.
    Stopped(&'static str),
    /// The core is up, or asks for a name: the chats or the name are shown.
    Chats,
}

/// What `start` has the pane say.
pub fn screen(start: Option<&Start>) -> Screen {
    let Some(s) = start else { return Screen::Chats };
    match s.phase {
        Phase::Up | Phase::Ask => Screen::Chats,
        Phase::Stopped(why) => Screen::Stopped(why),
        _ if s.installing => Screen::Installing,
        _ => Screen::Starting,
    }
}

impl Start {
    /// MkAppLaunch answered `rc` while nothing had started: a busy answer
    /// before any run is the install init does first.
    pub(super) fn note_install(&mut self, rc: i64) {
        self.installing = rc == EBUSY && self.starts == 0 && !self.again && !self.probe;
    }

    /// Ctrl+R on a stopped core: its starts and losses counted from none,
    /// launched at the next tick with the word it had. False when it had
    /// not stopped.
    pub fn restart(&mut self) -> bool {
        if !matches!(self.phase, Phase::Stopped(_)) {
            return false;
        }
        (self.losses, self.starts, self.probe, self.last) = (0, 0, false, i64::MIN);
        self.phase = Phase::Launch(self.word.clone());
        true
    }
}
