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
//! The window side of the city: its full screen and tick, the machine
//! looked at once a second, the feet of the user moved every tick in Street
//! and whoever is within their reach picked, and keys sent to the feet
//! while walking, else to the modes.

use nonos_app_skeleton::{App, AppManifest, EventOutcome, InputEvent, InputKind, PaintBuffer};

use super::app::{CityApp, LOOK_EVERY_MS};
use super::mode::Mode;
use city_scene::people::within_reach;
use city_scene::street::SQUARE;
use city_scene::Scene;

impl App for CityApp {
    fn manifest(&self) -> AppManifest {
        super::manifest::manifest()
    }

    fn min_size(&self) -> Option<(u32, u32)> {
        Some(super::least::LEAST)
    }

    fn tick_interval_ms(&self) -> i64 {
        16
    }

    fn after_first_frame(&mut self) -> bool {
        let _ = self.scene();
        false
    }

    fn on_tick(&mut self) -> bool {
        self.now = self.clock.now();
        super::recordings::follow_tick(self);
        let due = self.last_look.is_none_or(|t| self.now >= t + LOOK_EVERY_MS);
        if due || self.eyes.moved() {
            self.look();
        }
        if self.hud.mode == Mode::Street {
            let scene = self.scene.get_or_insert_with(Scene::new);
            self.feet.tick(&scene.street, self.now);
            let near = within_reach(&scene.figures, &self.feet.owner);
            self.hud.picked = near.unwrap_or(self.hud.picked);
            (self.hud.near, self.hud.at_hall) = (near.is_some(), self.feet.owner.at() < SQUARE);
        }
        true
    }

    fn on_event(&mut self, event: InputEvent) -> EventOutcome {
        let down = match event.kind {
            InputKind::KeyDown => true,
            InputKind::KeyUp => false,
            _ => return EventOutcome::Idle,
        };
        let walking = self.hud.mode == Mode::Street && self.square.draft.is_none();
        if walking && self.feet.key(event.code, down) {
            return EventOutcome::Repaint;
        }
        if !down {
            return EventOutcome::Idle;
        }
        super::act::on_key(self, event.code)
    }

    /// What was played since the last save is saved as the window closes.
    /// A save the file service refuses keeps the window open and says why
    /// (Fault::Save); closing again is the person's answer, and closes.
    fn close_requested(&mut self) -> bool {
        if self.close_refused {
            return true;
        }
        let now = self.clock.now();
        match self.store.closing(self.log.bytes(), now) {
            Ok(()) => true,
            Err(why) => {
                self.hud.faults.raise(now, super::fault::Fault::Save(why));
                self.close_refused = true;
                false
            }
        }
    }

    fn paint(&mut self, fb: &mut PaintBuffer) {
        let start = super::frametime::begin();
        super::paint::paint(self, fb);
        let moving = super::deco::moving(self.still);
        super::look_lines::motion_painted(&mut self.motion_said, moving, (fb.width, fb.height));
        super::frametime::end(start, (fb.width, fb.height));
        if let Some(line) = self.heap_said.at(self.clock.now(), nonos_libc::heap_stats().used) {
            nonos_libc::slice::bytes::debug_line(line.as_ref());
        }
    }
}
