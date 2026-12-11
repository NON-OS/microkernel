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
//! The playhead of the time slider: live at the end of the log, held at a moment, or
//! playing a stretch back at a speed until it catches up with the present.
//! Moments are log milliseconds; `now` is the clock the live log keeps.

/// The speeds a replay plays at.
pub const SPEEDS: [u64; 4] = [1, 4, 16, 64];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Playhead {
    Live,
    Held { at: u64 },
    Playing { from: u64, since: u64, speed: usize },
}

impl Playhead {
    /// The moment shown at clock `now`, never past it or before `first`.
    pub fn moment(&self, now: u64, first: u64) -> u64 {
        let at = match *self {
            Playhead::Live => now,
            Playhead::Held { at } => at,
            Playhead::Playing { from, since, speed } => {
                from + now.saturating_sub(since) * SPEEDS[speed]
            }
        };
        at.clamp(first.min(now), now)
    }

    /// Settles a replay that has reached the present back to live.
    pub fn settle(&mut self, now: u64) {
        if let Playhead::Playing { from, since, speed } = *self {
            if from + now.saturating_sub(since) * SPEEDS[speed] >= now {
                *self = Playhead::Live;
            }
        }
    }

    /// Moves the playhead by `by` ms and holds it there; past the present
    /// is live again.
    pub fn seek(&mut self, by: i64, now: u64, first: u64) {
        let at = self.moment(now, first) as i64 + by;
        *self = if at >= now as i64 {
            Playhead::Live
        } else {
            Playhead::Held { at: (at.max(first as i64)) as u64 }
        };
    }

    /// Plays from where it stands, or holds where it plays. Live has
    /// nothing ahead to play, so it holds.
    pub fn play_pause(&mut self, now: u64, first: u64) {
        let at = self.moment(now, first);
        *self = match *self {
            Playhead::Held { .. } => Playhead::Playing { from: at, since: now, speed: 0 },
            Playhead::Live | Playhead::Playing { .. } => Playhead::Held { at },
        };
    }

    /// The next speed up (`up`) or down, keeping the moment.
    pub fn speed(&mut self, up: bool, now: u64, first: u64) {
        if let Playhead::Playing { speed, .. } = *self {
            let next = if up { (speed + 1).min(SPEEDS.len() - 1) } else { speed.saturating_sub(1) };
            *self = Playhead::Playing { from: self.moment(now, first), since: now, speed: next };
        }
    }
}
