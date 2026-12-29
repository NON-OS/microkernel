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

use nonos_app_skeleton::{App, AppManifest, EventOutcome, InputEvent, PaintBuffer};

use nonos_toolkit::decorations::frame_bg;

use super::types::Terminal;
use crate::paint::chrome_ground::chrome_ground;
use crate::term::theme::choice::resolve;

impl App for Terminal {
    fn manifest(&self) -> AppManifest {
        self.manifest_inner()
    }

    fn on_event(&mut self, event: InputEvent) -> EventOutcome {
        self.on_event_front(event)
    }

    fn min_size(&self) -> Option<(u32, u32)> {
        Some(crate::term::manifest::LEAST)
    }

    fn wants_rect(&self) -> Option<nonos_app_skeleton::WorkRect> {
        crate::term::drop::rect(self.dropped)
    }

    fn paint(&mut self, fb: &mut PaintBuffer) {
        self.paint_front(fb)
    }

    fn on_tick(&mut self) -> bool {
        self.on_tick_front()
    }

    fn take_damage(&mut self) -> Option<crate::layout::Rect> {
        self.take_damage_front()
    }

    fn paint_whole_next(&mut self) {
        // The input row alone would land on a buffer out of date elsewhere.
        (self.partial, self.world.dmg.whole) = (false, true);
    }

    fn painted_damage_alone(&self) -> bool {
        self.row_painted
    }

    fn focus_changed(&mut self, focused: bool) {
        self.world.focus(focused, nonos_libc::mk_uptime_ms());
    }

    fn tick_interval_ms(&self) -> i64 {
        30
    }

    fn titlebar_accessory_w(&self) -> u32 {
        self.accessory_w()
    }

    fn frame_ground(&self) -> Option<u32> {
        // The world is a picture of its own, on a solid window.
        (!self.world.on).then(|| chrome_ground(resolve(self.theme).0.bg, frame_bg()))
    }

    fn paint_accessory(&mut self, fb: &mut PaintBuffer) {
        self.paint_accessory_inner(fb)
    }

    fn on_accessory_event(&mut self, event: InputEvent) -> EventOutcome {
        self.accessory_event(event)
    }

    fn peer_frame(&mut self, sender: u32, frame: &[u8]) -> bool {
        self.store_frame(sender, frame)
    }

    fn close_requested(&mut self) -> bool {
        self.hang_up_all();
        true
    }
}
