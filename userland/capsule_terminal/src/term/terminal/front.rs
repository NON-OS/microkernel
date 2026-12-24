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

//! The front of the window: the world (crate::world), which takes keys first, or the shell.

use nonos_app_skeleton::{EventOutcome, InputEvent, PaintBuffer};

use super::types::Terminal;

impl Terminal {
    pub(super) fn on_event_front(&mut self, event: InputEvent) -> EventOutcome {
        let was_on = self.world.on;
        if let Some(outcome) = self.world.key(&event) {
            self.world_handoff();
            self.key_at = 0;
            (self.partial, self.whole_owed) = (false, true);
            return outcome;
        }
        // A key typed in the world brought the shell in front: draw it whole.
        if was_on {
            self.world_handoff();
            (self.partial, self.whole_owed) = (false, true);
        }
        let before = self.frame_key();
        let key = event.kind == nonos_app_skeleton::InputKind::KeyDown;
        // A key-down alone is timed (key_timing.rs).
        let now = if key { nonos_libc::mk_uptime_ms().max(1) } else { 0 };
        let tab = (self.active, self.tabs.len());
        let outcome = self.on_event_inner(event);
        let was = if tab == (self.active, self.tabs.len()) { self.key_at } else { 0 };
        let repaint = outcome == EventOutcome::Repaint;
        self.key_at = super::key_timing::timed_from(was, now, key, repaint);
        // Palette keys change an overlay outside the shell input row. A key
        // that comes before the frame an earlier one asked for (Ctrl+L, then
        // a letter) leaves that frame whole.
        let line = key && repaint && !self.palette.open && self.frame_key() == before && !was_on;
        self.line_only = line && !self.whole_owed;
        self.uptime_only = false;
        self.whole_owed |= outcome == EventOutcome::Repaint && !self.line_only;
        if outcome == EventOutcome::Close {
            self.hang_up_all();
        }
        outcome
    }

    pub(super) fn paint_front(&mut self, fb: &mut PaintBuffer) {
        if !self.world.on {
            return self.paint_inner(fb);
        }
        self.partial = false;
        self.row_painted = self.world.paint(fb, self.font_scale);
    }

    pub(super) fn on_tick_front(&mut self) -> bool {
        let repaint = self.on_tick_inner();
        self.line_only &= !repaint;
        if self.world.on {
            let fed = self.world_feed();
            let moved = self.world.tick(nonos_libc::mk_uptime_ms());
            // The door into the console closed behind: draw the shell whole.
            self.whole_owed |= !self.world.on;
            return moved || fed;
        }
        repaint
    }

    pub(super) fn take_damage_front(&mut self) -> Option<crate::layout::Rect> {
        if !self.world.on {
            return self.take_damage_inner();
        }
        (self.line_only, self.uptime_only) = (false, false);
        self.world.take_damage()
    }
}
