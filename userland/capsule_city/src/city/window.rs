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
//! looked at once a second, the feet of the owner moved every tick in Street
//! and whoever is within their reach picked, and keys sent to the feet
//! while walking, else to the modes.

use nonos_app_skeleton::{App, AppManifest, EventOutcome, InputEvent, InputKind, PaintBuffer};

use super::app::{CityApp, LOOK_EVERY_MS};
use super::mode::Mode;
use nonos_city::street::reach::{at_hall, within_reach};

impl App for CityApp {
    fn manifest(&self) -> AppManifest {
        super::manifest::manifest()
    }

    fn wants_full_screen(&self) -> bool {
        true
    }

    fn tick_interval_ms(&self) -> i64 {
        16
    }

    fn on_tick(&mut self) -> bool {
        self.now = self.clock.now();
        if self.last_look.is_none_or(|t| self.now >= t + LOOK_EVERY_MS) {
            self.look();
        }
        if self.hud.mode == Mode::Street {
            let city = self.tape.head();
            self.feet.tick(city, self.now);
            let w = self.feet.walker;
            let near = within_reach(city, &w, self.now);
            self.hud.picked = near.unwrap_or(self.hud.picked);
            (self.hud.near, self.hud.at_hall) = (near.is_some(), at_hall(&w));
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

    fn paint(&mut self, fb: &mut PaintBuffer) {
        super::paint::paint(self, fb);
    }
}
