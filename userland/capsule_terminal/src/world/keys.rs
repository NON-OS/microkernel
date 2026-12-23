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

//! The world's keys. The window gets real key-down and key-up events from
//! the input router, so walking follows exactly what is held: arrows or
//! W A S D, any two at once for a diagonal, and stopping the moment the
//! last is let go. E acts where the figure stands (`act`); a click walks
//! it to a place and uses it (`click`); Ctrl+` steps between the world and
//! the shell from anywhere. Any other letter steps into the shell and is
//! typed there (`typed`).

use nonos_app_skeleton::{EventOutcome, InputEvent, InputKind, KEY_ESC, KEY_F1, MOD_CTRL};

use super::held::bit;
use super::World;

/// The key that steps between the world and the shell.
const STEP_KEY: u32 = '`' as u32;

impl World {
    /// While the world is in front it takes every key but one typed for
    /// the shell, so none reaches the hidden shell. None when the shell is
    /// in front, or was just brought there for the key, and the key is not
    /// Ctrl+`.
    pub fn key(&mut self, e: &InputEvent) -> Option<EventOutcome> {
        let down = e.is_key_down();
        if down && e.code == STEP_KEY && e.flags & MOD_CTRL != 0 {
            self.open_door(self.on, nonos_libc::mk_uptime_ms());
            return Some(EventOutcome::Repaint);
        }
        if !self.on {
            return None;
        }
        if self.paged() {
            return Some(if down { self.read_book(e.code) } else { EventOutcome::Idle });
        }
        if down && (e.code == KEY_F1 || e.code == KEY_ESC && self.guide.card) {
            self.guide.card = !self.guide.card;
            return Some(EventOutcome::Repaint);
        }
        if down && self.act(e.code) {
            return Some(EventOutcome::Repaint);
        }
        if self.click(e) {
            return Some(EventOutcome::Repaint);
        }
        if down && super::typed::for_the_shell(e.code, e.flags) {
            self.step_in_now();
            return None;
        }
        match e.kind {
            InputKind::KeyDown => self.held.down(bit(e.code), e.timestamp_ns),
            InputKind::KeyUp => self.held.up(bit(e.code), e.timestamp_ns),
            _ => {}
        }
        super::log::held(self.held.bits, self.scene.as_ref().map(|s| s.figure_at()));
        Some(EventOutcome::Idle)
    }
}
