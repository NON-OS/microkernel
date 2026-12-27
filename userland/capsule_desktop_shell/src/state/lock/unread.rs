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

//! The lock record could not be read in time. The lock never opens for it
//! and the record is never dropped for it: past `DEADLINE_MS` of waiting the
//! screen says so plainly and, where the field was, offers Try again (the
//! disk and the keyring asked at once, and the wait counted afresh) and
//! Power off (the power-off question). An answer that comes late is taken
//! as it would have been in time, and the screen is the lock it was.

use nonos_app_skeleton::{KEY_LEFT, KEY_RIGHT, KEY_TAB};

use super::geometry::{inside, Rect4};
use super::keys::KEY_ENTER;

/// How long the lock waits for the record before it says it cannot be read.
pub const DEADLINE_MS: i64 = 30_000;

/// What a button asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    TryAgain,
    PowerOff,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Unread {
    /// When this wait for the record began (uptime ms).
    since_ms: Option<i64>,
    /// Power off holds the ring; Try again does otherwise.
    on_power: bool,
    /// Whether the buttons were up at the last tick.
    shown: bool,
}

impl Unread {
    /// Counts the wait while the lock waits for the record, and forgets it
    /// once it does not. True when the buttons came or went.
    pub fn tick(&mut self, waiting: bool, now_ms: i64) -> bool {
        let was = self.shown;
        match (waiting, self.since_ms) {
            (true, None) => self.since_ms = Some(now_ms),
            (false, _) => *self = Unread::default(),
            _ => {}
        }
        self.shown = self.past(now_ms);
        was != self.shown
    }

    /// Whether the record has been waited for past the deadline.
    pub fn past(&self, now_ms: i64) -> bool {
        self.since_ms.is_some_and(|s| now_ms.saturating_sub(s) >= DEADLINE_MS)
    }

    /// Try again pressed: the wait counts afresh from `now_ms`.
    pub fn again(&mut self, now_ms: i64) {
        self.since_ms = Some(now_ms);
        self.on_power = false;
    }

    /// The button with the ring.
    pub fn focused(&self) -> Act {
        if self.on_power {
            Act::PowerOff
        } else {
            Act::TryAgain
        }
    }

    /// A key while the buttons are up: Tab and the arrows move the ring,
    /// Enter presses the button that has it.
    pub fn key(&mut self, code: u32) -> Option<Act> {
        match code {
            KEY_TAB => self.on_power = !self.on_power,
            KEY_LEFT => self.on_power = false,
            KEY_RIGHT => self.on_power = true,
            KEY_ENTER => return Some(self.focused()),
            _ => {}
        }
        None
    }

    /// A press at (`x`, `y`) on the output whose field is `field`.
    pub fn press(&self, field: Rect4, x: u32, y: u32) -> Option<Act> {
        let [again, off] = buttons(field);
        if inside(again, x, y) {
            Some(Act::TryAgain)
        } else if inside(off, x, y) {
            Some(Act::PowerOff)
        } else {
            None
        }
    }
}

/// Try again and Power off, side by side where the field is, a gap apart.
pub fn buttons(field: Rect4) -> [Rect4; 2] {
    let (x, y, w, h) = field;
    let gap = (w / 16).max(1).min(w);
    let half = w.saturating_sub(gap) / 2;
    [(x, y, half, h), (x + w - half, y, half, h)]
}
