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
//! The window clock and its look at the machine: the bounds of the live tape,
//! log time in the live log, and once a second the machine sensed, the
//! Agora heard and answered, the log saved.

use nonos_city::recorder::Bounds;

use super::app::CityApp;

impl CityApp {
    /// The bounds of the live tape: it ends at the present.
    pub(super) fn live_bounds(&self) -> Bounds {
        Bounds { clock: self.now, first: self.tape.span().0, end: self.now }
    }

    /// Log time in the live log: the clock less where a fork began.
    pub(super) fn log_time(&self) -> u64 {
        self.now.saturating_sub(self.tape.shift())
    }

    pub(super) fn look(&mut self) {
        // A record the log refuses ends this look; the next one tries again.
        let t = self.log_time();
        let _ = self.eyes.look(&mut self.log, t);
        let _ = self.tape.catch_up(self.log.bytes());
        let open = super::square::open_to_visitors(self);
        let records = self.log.len();
        self.square.look(&mut self.log, t, records, open);
        let _ = self.tape.catch_up(self.log.bytes());
        self.store.tend(self.log.bytes(), self.now);
        self.last_look = Some(self.now);
    }
}
