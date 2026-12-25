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

//! Toasts put up: a notice, or a held one.

use super::super::toast::{spoken, Toast, UptimeMs, SPOKEN_MAX, TOAST_HELD_MS, TOAST_LIFETIME_MS};
use super::super::NotifyLevel;
use super::queue::{ToastQueue, MAX_TOASTS};

impl ToastQueue {
    /// A transient notice, up for `TOAST_LIFETIME_MS`.
    pub fn push(&mut self, text: &[u8], level: NotifyLevel, now: UptimeMs) {
        self.push_for(text, level, now, TOAST_LIFETIME_MS);
    }

    /// A notice held up for `TOAST_HELD_MS` by design (the store's health,
    /// said once per boot). Bounded all the same, and dismissed by a press.
    pub fn push_held(&mut self, text: &[u8], level: NotifyLevel, now: UptimeMs) {
        self.push_for(text, level, now, TOAST_HELD_MS);
    }

    /// A notice still up says it already: the repeat is dropped, and the
    /// one shown keeps the expiry of its first showing. Re-arming it on every
    /// repeat ("Terminal opened" on each of a run of quick launches) would
    /// keep it up for as long as the repeats came.
    ///
    /// A full panel takes none down to make room: the notice waits, in the
    /// order it came, and goes up when one up leaves (wait.rs). The oldest up
    /// used to make way, and a burst of notices showed the last three, the
    /// rest gone before a frame was drawn.
    fn push_for(&mut self, text: &[u8], level: NotifyLevel, now: UptimeMs, lifetime_ms: i64) {
        self.expire(now);
        let toast = Toast::new(text, level, now, lifetime_ms);
        let known = |t: &Toast| t.says_as(&toast);
        if self.entries.iter().flatten().chain(self.waiting.iter().flatten()).any(known) {
            return;
        }
        if self.entries.iter().any(|e| e.is_none()) {
            self.put_up(toast);
        } else {
            self.wait(toast);
        }
    }

    /// `toast` on the panel's first free place, sounded and said as it goes
    /// up, with the others up and waiting beside it.
    pub(super) fn put_up(&mut self, toast: Toast) {
        let Some(slot) = self.entries.iter_mut().find(|e| e.is_none()) else { return };
        *slot = Some(toast);
        self.generation = self.generation.wrapping_add(1);
        // Marked, not played: the tone goes out on the clock tick, so no drag
        // handler waits on the audio service to finish a toast.
        crate::sound::mark(toast.level);
        // Said once, as it goes up: a repeat returned above and is not said.
        let more = self.entries.iter().flatten().count() - 1 + self.waiting();
        let mut line = [0u8; SPOKEN_MAX];
        let n = spoken(&toast.text[..toast.len], toast.level, more, &mut line);
        crate::sound::speak(&line[..n]);
    }
}

const _: () = assert!(MAX_TOASTS > 0);
