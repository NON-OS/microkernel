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
//! Standing on the tape: the city at a moment, and a cursor a replay moves
//! forward a frame at a time, folding only the records between, going back
//! to the nearest keyframe only when the moment goes back.

use nonos_eventlog::records_after;

use super::tape::Tape;
use crate::world::City;

impl Tape {
    /// The city as it stood at `t_ms`: every record up to and including
    /// that moment folded, none after.
    pub fn at(&self, log: &[u8], t_ms: u64) -> City {
        self.scrub(log, t_ms).city
    }

    /// A cursor standing at `t_ms`, to move forward from cheaply.
    pub fn scrub(&self, log: &[u8], t_ms: u64) -> Scrub {
        if t_ms >= self.head.city.t_ms {
            return Scrub { city: self.head.city.clone(), offset: self.head.offset, at: t_ms };
        }
        let from =
            self.keys.iter().rposition(|k| k.city.records == 0 || k.city.t_ms <= t_ms).unwrap_or(0);
        let key = &self.keys[from];
        let mut s = Scrub { city: key.city.clone(), offset: key.offset, at: key.city.t_ms };
        self.forward(log, &mut s, t_ms);
        s
    }

    /// Moves `s` on to `t_ms`, folding the records between; a moment
    /// before where it stands is a new `scrub`.
    pub fn forward(&self, log: &[u8], s: &mut Scrub, t_ms: u64) {
        if t_ms < s.at {
            *s = self.scrub(log, t_ms);
            return;
        }
        let mut after = records_after(log, s.offset);
        loop {
            let at = after.offset();
            match after.next() {
                Some(Ok(record)) if record.head.t_ms + self.shift <= t_ms => {
                    s.city.apply_shifted(&record, self.shift);
                }
                _ => {
                    s.offset = at;
                    break;
                }
            }
        }
        s.at = t_ms;
    }
}

/// A place on the tape: the city there and where its next record starts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Scrub {
    pub city: City,
    offset: usize,
    at: u64,
}
