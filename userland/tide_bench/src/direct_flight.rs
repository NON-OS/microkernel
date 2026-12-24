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

//! How busy the reader threads kept the drives: seconds with no read in
//! flight and the mean number in flight, from the first read to now, so a
//! streamed run under the rate of the drive tells a starved queue from
//! slow reads.

use std::sync::Mutex;
use std::time::Instant;

#[derive(Default)]
pub(crate) struct Flight(Mutex<Tally>);

#[derive(Default)]
struct Tally {
    first: Option<Instant>,
    last: Option<Instant>,
    now: usize,
    idle: f64,
    /// Reads in flight times seconds.
    area: f64,
}

impl Tally {
    /// Moves the clock to `t`, counting the time since the last move.
    fn step(&mut self, t: Instant) {
        if let Some(last) = self.last {
            let dt = t.saturating_duration_since(last).as_secs_f64();
            self.area += dt * self.now as f64;
            if self.now == 0 {
                self.idle += dt;
            }
        }
        self.first.get_or_insert(t);
        self.last = Some(t);
    }
}

impl Flight {
    /// A read begins (`+1`) or ends (`-1`).
    pub(crate) fn change(&self, up: bool) {
        let Ok(mut t) = self.0.lock() else { return };
        t.step(Instant::now());
        t.now = if up { t.now.saturating_add(1) } else { t.now.saturating_sub(1) };
    }

    /// Seconds with no read in flight, and the mean in flight.
    pub(crate) fn said(&self) -> (f64, f64) {
        let Ok(mut t) = self.0.lock() else { return (0.0, 0.0) };
        t.step(Instant::now());
        let span = match (t.first, t.last) {
            (Some(a), Some(b)) => b.saturating_duration_since(a).as_secs_f64(),
            _ => 0.0,
        };
        (t.idle, if span > 0.0 { t.area / span } else { 0.0 })
    }
}
