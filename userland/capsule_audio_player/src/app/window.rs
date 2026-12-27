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

//! The player as the app skeleton sees it: its manifest, its events, its
//! paint, its ticks and how often they come.

use nonos_app_skeleton::input::text::is_paste;
use nonos_app_skeleton::{
    App, AppManifest, EventOutcome, InputEvent, InputKind, PaintBuffer, WindowKind,
};

use super::{PlayerApp, FETCH_TICK_MS, INPUT_MASK, TAG_MS, WINDOW_H, WINDOW_ID, WINDOW_W};
use crate::ui;
use crate::ui::View;

impl App for PlayerApp {
    fn manifest(&self) -> AppManifest {
        AppManifest {
            title: b"Resonare",
            window_id: WINDOW_ID,
            kind: WindowKind::Normal,
            initial_x: 60,
            initial_y: 40,
            width: WINDOW_W,
            height: WINDOW_H,
            input_kind_mask: INPUT_MASK,
        }
    }

    fn after_first_frame(&mut self) -> bool {
        self.first_load();
        true
    }

    fn on_event(&mut self, event: InputEvent) -> EventOutcome {
        if let Some(out) = self.on_pointer(&event) {
            return out;
        }
        let out = match event.kind {
            InputKind::ButtonDown => self.on_press(event.x, event.y),
            InputKind::Wheel => self.on_wheel(event.delta_y),
            InputKind::KeyDown if self.ui.view == View::Search && is_paste(&event) => {
                self.paste();
                EventOutcome::Repaint
            }
            InputKind::KeyDown => self.on_key(event.code, event.flags),
            _ => EventOutcome::Idle,
        };
        self.settled(out)
    }

    fn paint(&mut self, fb: &mut PaintBuffer) {
        self.paint_frame(fb);
    }

    fn on_tick(&mut self) -> bool {
        // Followed on every tick whatever else the tick does, so a load or a
        // rescan never leaves a finished download unplayed.
        // A few files' tags a tick, so a large library fills in while the
        // window stays live and play goes on (`library/tag_pass.rs`).
        let tagged = self.library.untagged() && self.library.tag_some(TAG_MS);
        let fetched = self.poll_fetch() | self.poll_master() | tagged;
        self.tick_rest() || fetched
    }

    fn busy(&self) -> bool {
        ui::control::playing(&self.transport)
            || self.loading.is_some()
            || self.fetching.is_some()
            || self.library.untagged()
    }

    fn tick_interval_ms(&self) -> i64 {
        if ui::control::playing(&self.transport)
            || self.loading.is_some()
            || self.library.untagged()
        {
            10
        } else if self.fetching.is_some() {
            // The progress of the bar, and the outcome picked up within a beat.
            FETCH_TICK_MS
        } else {
            500
        }
    }
}
