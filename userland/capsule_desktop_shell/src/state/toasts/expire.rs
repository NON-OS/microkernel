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

//! Toasts going: their time up, or the panel pressed.

use super::super::toast::UptimeMs;
use super::queue::{ToastQueue, MAX_TOASTS};

impl ToastQueue {
    /// Takes down every toast whose time is up at `now`. Those left close
    /// up in the order they came, the oldest first, so a toast put up next
    /// goes after them and the one a full queue trims is the oldest: a gap
    /// left at the front filled by a new toast made it the first one
    /// trimmed, before the older ones behind it.
    pub fn expire(&mut self, now: UptimeMs) -> bool {
        let mut kept = [None; MAX_TOASTS];
        let mut n = 0;
        for toast in self.entries.iter().flatten().filter(|t| !t.over(now)) {
            kept[n] = Some(*toast);
            n += 1;
        }
        let changed = n != self.entries.iter().flatten().count();
        if changed {
            self.entries = kept;
            self.generation = self.generation.wrapping_add(1);
        }
        // Every place a toast left is taken by the next that waits.
        self.come_up(now) || changed
    }

    /// Dismiss every toast up: a press on the panel puts it away. Those that
    /// wait come up on the next pass of the loop (`expire`), unseen yet.
    pub fn clear(&mut self) {
        if !self.is_empty() {
            self.generation = self.generation.wrapping_add(1);
        }
        self.entries = [None; MAX_TOASTS];
    }
}
