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
use nonos_eventlog::Event;

use super::app::CityApp;
use super::fault::Fault;

impl CityApp {
    /// The bounds of the live tape: it ends at the present.
    pub(super) fn live_bounds(&self) -> Bounds {
        Bounds { clock: self.now, first: self.tape.span().0, end: self.now }
    }

    /// Log time in the live log: the clock less where a fork began.
    pub(super) fn log_time(&self) -> u64 {
        self.now.saturating_sub(self.tape.shift())
    }

    /// Folds what the live log gained onto the tape, naming a log the
    /// tape cannot fold.
    pub(super) fn fold(&mut self) {
        let r = self.tape.catch_up(self.log.bytes());
        self.hud.faults.note(self.now, r, Fault::Fold);
    }

    /// Writes `event` at log time `t` and folds it, naming a record the
    /// log refuses.
    pub(super) fn write(&mut self, t: u64, event: &Event) {
        super::log_room::keep_room(&mut self.log);
        let r = self.log.append(t, event);
        if self.hud.faults.note(self.now, r, Fault::Write).is_some() {
            self.fold();
        }
    }

    pub(super) fn look(&mut self) {
        // A record the log refuses ends this look and is named; the next
        // look tries again.
        let (t, now) = (self.log_time(), self.now);
        super::log_room::keep_room(&mut self.log);
        let r = self.eyes.look(&mut self.log, t);
        if let Some(why) = self.hud.faults.note(now, r, Fault::Look).and_then(|f| f.why) {
            self.hud.faults.raise(now, Fault::Unread(why));
        }
        self.fold();
        let open = super::square::open_to_visitors(self);
        let records = self.log.len();
        let r = self.square.look(&mut self.log, t, records, open);
        self.hud.faults.note(now, r, Fault::Write);
        self.fold();
        let r = self.store.tend(self.log.bytes(), now);
        self.hud.faults.note(now, r, Fault::Save);
        self.last_look = Some(now);
    }
}
