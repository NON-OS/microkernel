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

//! A toast's text, level and times.

use super::super::NotifyLevel;
use super::clean::clean;
use super::times::UptimeMs;

pub const TOAST_TEXT_MAX: usize = 48;

#[derive(Clone, Copy)]
pub struct Toast {
    pub text: [u8; TOAST_TEXT_MAX],
    pub len: usize,
    pub level: NotifyLevel,
    /// When it was first shown. A repeat of it never moves this.
    pub shown_at_ms: i64,
    pub expires_at_ms: i64,
}

impl Toast {
    /// The words made fit to show (clean.rs): text longer than the box
    /// holds is cut, cleanly, rather than refused.
    pub fn new(text: &[u8], level: NotifyLevel, now: UptimeMs, lifetime_ms: i64) -> Self {
        let mut words = [0; TOAST_TEXT_MAX];
        let len = clean(text, &mut words);
        Toast {
            text: words,
            len,
            level,
            shown_at_ms: now.0,
            expires_at_ms: now.0.saturating_add(lifetime_ms),
        }
    }

    /// Whether this says what `other` says, at its level.
    pub fn says_as(&self, other: &Toast) -> bool {
        self.level == other.level && self.text[..self.len] == other.text[..other.len]
    }

    /// The same notice shown from `now`, for as long as it was to be up.
    pub fn shown_from(&self, now: UptimeMs) -> Self {
        let lifetime = self.expires_at_ms.saturating_sub(self.shown_at_ms);
        Toast { shown_at_ms: now.0, expires_at_ms: now.0.saturating_add(lifetime), ..*self }
    }

    /// Whether its time is up at `now`. A reading behind the time it was
    /// shown (a clock that went back) ends it too, rather than holding it
    /// until the clock catches up.
    pub fn over(&self, now: UptimeMs) -> bool {
        now.0 >= self.expires_at_ms || now.0 < self.shown_at_ms
    }
}
