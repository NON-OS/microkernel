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

//! What the radio says about itself.

use crate::firmware::gen3::outcome::STAGE_READY;
use crate::firmware::gen3::start::rf_killed;

use super::state::{Radio, State};

/// The client's stage code for a firmware restart under way; the step is
/// the try.
const STAGE_RESTARTING: u8 = 9;

impl Radio {
    /// The hardware RF-kill switch has the radio off, read from the card
    /// each time it is asked, so flipping the switch shows at once. Known
    /// only while the card is up; a card that is down says nothing of it.
    pub fn rf_killed(&self) -> bool {
        match &self.state {
            State::Up(up) => rf_killed(up.dev.m),
            _ => false,
        }
    }

    /// The firmware is up and scanning.
    pub fn scanning(&self) -> bool {
        matches!(self.state, State::Up(_))
    }

    /// The firmware is down and due a restart once its rest ends.
    pub fn restarting(&self) -> bool {
        matches!(self.state, State::Restarting(_))
    }

    /// The stage code, step and detail word for the status reply.
    pub fn stage(&self) -> (u8, u8, u32) {
        match &self.state {
            State::Up(_) => (STAGE_READY, 0, 0),
            State::Restarting(r) => (STAGE_RESTARTING, r.restarts.tries(), 0),
            State::Down(f) => (f.stage(), f.step(), f.detail()),
        }
    }

    /// Sweeps completed, sweeps stalled, and frames received.
    pub fn counts(&self) -> (u32, u32, u32) {
        (self.sweep.completed, self.sweep.stalled, self.sweep.frames)
    }
}
