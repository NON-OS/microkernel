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

//! An app asking for full screen (`App::wants_full_screen`): from its first
//! frame, as a window that opens full screen, or while it does something,
//! as Video while it plays. The runner takes the window full screen the way
//! the green button does, through one path (maximize.rs), so the dock hides
//! and green restores the rect the window had.
//!
//! The ask follows changes only, and gives back only what it took: a window
//! the person made full screen with green stays so when the app stops
//! asking, and green pressed while the app asks is the choice of the person,
//! which the next change of the app does not undo. An enter the system refused
//! (no surface the size of the screen, as a 4K window on a tight machine)
//! is asked again after RETRY_MS, not given up: once only, the window stayed
//! at its first size for the whole run.

/// What the runner does with the window this frame.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Turn {
    Stay,
    Enter,
    Leave,
}

#[derive(Clone, Copy)]
pub struct FullScreenAsk {
    /// The ask of the app as last seen.
    seen: bool,
    /// The window is full screen because the app asked, not by green.
    by_ask: bool,
    /// After a refused enter, the uptime ms before which none is tried.
    wait_until: i64,
}

/// The wait after a refused enter before the ask is tried again.
pub const RETRY_MS: i64 = 1000;

impl FullScreenAsk {
    pub const fn new() -> Self {
        Self { seen: false, by_ask: false, wait_until: 0 }
    }

    /// The app ask this frame (`want`), with the window full screen or not
    /// (`full`).
    pub fn step(&mut self, want: bool, full: bool) -> Turn {
        if want == self.seen {
            return Turn::Stay;
        }
        self.seen = want;
        if want && !full {
            self.by_ask = true;
            return Turn::Enter;
        }
        if !want && full && self.by_ask {
            self.by_ask = false;
            return Turn::Leave;
        }
        self.by_ask = false;
        Turn::Stay
    }

    /// `step` at uptime `now_ms`: nothing while a refused enter waits.
    pub fn step_at(&mut self, want: bool, full: bool, now_ms: i64) -> Turn {
        if now_ms < self.wait_until {
            return Turn::Stay;
        }
        self.step(want, full)
    }

    /// The enter `step` gave was not taken: the ask stands, tried again
    /// from `now_ms` plus RETRY_MS.
    pub fn refused(&mut self, now_ms: i64) {
        (self.seen, self.by_ask, self.wait_until) = (false, false, now_ms + RETRY_MS);
    }

    /// The person pressed green (or resized the window): what the window is
    /// now is theirs.
    pub fn person_chose(&mut self) {
        self.by_ask = false;
    }
}

impl Default for FullScreenAsk {
    fn default() -> Self {
        Self::new()
    }
}
