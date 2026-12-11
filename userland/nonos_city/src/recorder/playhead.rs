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
//! playing a stretch back at a speed until it reaches the end. Moments are
//! log milliseconds. `clock` is what drives playback; `end` is the last
//! moment there is, the present for a live log and the last record for a
//! recording; `first` is the start of the tape.

/// The speeds a replay plays at.
pub const SPEEDS: [u64; 4] = [1, 4, 16, 64];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Playhead {
    Live,
    Held { at: u64 },
    Playing { from: u64, since: u64, speed: usize },
}

/// Where the tape is, for the playhead: the clock and the bounds of the tape.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bounds {
    pub clock: u64,
    pub first: u64,
    pub end: u64,
}

impl Playhead {
    /// The moment shown, never past the end or before the start.
    pub fn moment(&self, b: Bounds) -> u64 {
        let at = match *self {
            Playhead::Live => b.end,
            Playhead::Held { at } => at,
            Playhead::Playing { from, since, speed } => {
                from + b.clock.saturating_sub(since) * SPEEDS[speed]
            }
        };
        at.clamp(b.first.min(b.end), b.end)
    }

    /// A replay that has reached the end is live again.
    pub fn settle(&mut self, b: Bounds) {
        if matches!(self, Playhead::Playing { .. }) && self.moment(b) >= b.end {
            *self = Playhead::Live;
        }
    }

    /// Moves the playhead by `by` ms and holds it there; at or past the end
    /// is live again.
    pub fn seek(&mut self, by: i64, b: Bounds) {
        let at = self.moment(b) as i64 + by;
        *self = if at >= b.end as i64 {
            Playhead::Live
        } else {
            Playhead::Held { at: at.max(b.first as i64) as u64 }
        };
    }

    /// Plays from where it is held, or holds where it plays. Live has
    /// nothing ahead to play, so it holds.
    pub fn play_pause(&mut self, b: Bounds) {
        let at = self.moment(b);
        *self = match *self {
            Playhead::Held { .. } => Playhead::Playing { from: at, since: b.clock, speed: 0 },
            Playhead::Live | Playhead::Playing { .. } => Playhead::Held { at },
        };
    }

    /// The next speed up (`up`) or down, keeping the moment.
    pub fn speed(&mut self, up: bool, b: Bounds) {
        if let Playhead::Playing { speed, .. } = *self {
            let next = if up { (speed + 1).min(SPEEDS.len() - 1) } else { speed.saturating_sub(1) };
            *self = Playhead::Playing { from: self.moment(b), since: b.clock, speed: next };
        }
    }
}
