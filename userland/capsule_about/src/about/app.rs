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

use super::event::on_event;
use super::manifest::manifest;
use super::state::State;
use super::ui::frame;

pub struct About {
    state: State,
}

impl About {
    pub fn new() -> Self {
        About { state: State::new() }
    }
}

impl Default for About {
    fn default() -> Self {
        Self::new()
    }
}

impl App for About {
    fn manifest(&self) -> AppManifest {
        manifest()
    }
    fn on_event(&mut self, event: InputEvent) -> EventOutcome {
        on_event(&mut self.state, event)
    }
    fn after_first_frame(&mut self) -> bool {
        self.state.sample();
        true
    }
    fn paint(&mut self, fb: &mut PaintBuffer) {
        frame(&mut self.state, fb);
    }
    fn on_tick(&mut self) -> bool {
        self.state.refresh_proofs()
    }
}
