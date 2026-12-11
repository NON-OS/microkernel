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
//! The time slider side of the city: the playhead, the cursor a replay
//! moves forward, and forks. A fork is cut at the moment shown; the city
//! goes on from there in a new log, and the old one is kept on disk as the
//! the parent of fork.

use nonos_city::recorder::{fork, Bounds, Playhead, Scrub, Tape};
use nonos_city::City;
use nonos_eventlog::{LogError, LogWriter};

pub struct Timeline {
    pub playhead: Playhead,
    scrub: Option<Scrub>,
}

impl Timeline {
    pub fn new() -> Timeline {
        Timeline { playhead: Playhead::Live, scrub: None }
    }

    /// The city to draw within `b`, and the moment it stands at.
    pub fn city<'a>(&'a mut self, tape: &'a Tape, log: &[u8], b: Bounds) -> (&'a City, u64) {
        self.playhead.settle(b);
        let at = self.playhead.moment(b);
        if self.playhead == Playhead::Live {
            self.scrub = None;
            return (tape.head(), b.end);
        }
        match &mut self.scrub {
            Some(s) => tape.forward(log, s, at),
            None => self.scrub = Some(tape.scrub(log, at)),
        }
        (self.scrub.as_ref().map_or(tape.head(), |s| &s.city), at)
    }

    /// Cuts a fork at the moment shown: `log` and `tape` become those of the fork,
    /// and the log it was cut from is handed back to be kept. Live has no
    /// past moment to cut at, and a moment before the first record of this log
    /// was its parent to fork.
    pub fn fork(
        &mut self,
        log: &mut LogWriter,
        tape: &mut Tape,
        b: Bounds,
        id: [u8; 16],
    ) -> Result<Option<LogWriter>, LogError> {
        if self.playhead == Playhead::Live {
            return Ok(None);
        }
        let shown = tape.at(log.bytes(), self.playhead.moment(b)).records;
        let Some(seq) = shown.checked_sub(tape.base_records() + 1) else { return Ok(None) };
        let forked = fork(log.bytes(), seq, id)?;
        let cut = tape.at_record(log.bytes(), seq);
        let shift = cut.t_ms;
        let mut next = Tape::new(cut, shift);
        next.catch_up(forked.bytes())?;
        *tape = next;
        self.playhead = Playhead::Live;
        self.scrub = None;
        Ok(Some(core::mem::replace(log, forked)))
    }
}

impl Default for Timeline {
    fn default() -> Timeline {
        Timeline::new()
    }
}
