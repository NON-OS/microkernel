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

use alloc::boxed::Box;

use nonos_app_skeleton::{App, AppManifest, EventOutcome, InputEvent, PaintBuffer};
use nonos_libc::mk_uptime_ms;

use super::event::on_event;
use super::manifest::manifest;
use super::paint::paint;
use super::view::View;
use crate::link::Transport;
use crate::model::screen::screen;
use crate::model::state::Model;
use crate::serve::open;

/// How often the window asks the transport for frames.
const TICK_MS: i64 = 250;

pub struct SimplexUi {
    pub model: Model,
    pub link: Box<dyn Transport>,
    /// The last `corrId` sent.
    pub corr: u32,
    /// Seconds until the core is tried again by itself, as last painted.
    pub again_s: Option<i64>,
    /// The window's size as last painted, where a press is placed.
    pub size: (u32, u32),
}

impl SimplexUi {
    pub fn new() -> Self {
        SimplexUi { model: Model::new(), link: open(), corr: 0, again_s: None, size: (0, 0) }
    }
}

impl App for SimplexUi {
    fn manifest(&self) -> AppManifest {
        manifest()
    }

    fn min_size(&self) -> Option<(u32, u32)> {
        Some(super::manifest::LEAST)
    }

    fn on_event(&mut self, event: InputEvent) -> EventOutcome {
        on_event(self, event)
    }

    fn paint(&mut self, fb: &mut PaintBuffer) {
        self.size = (fb.width, fb.height);
        let screen = screen(self.link.start().map(|s| &*s));
        paint(fb, &View::new(&self.model, screen, self.again_s));
    }

    /// Told by the window manager when the window gains or loses the keyboard.
    fn focus_changed(&mut self, focused: bool) {
        self.model.in_front = focused;
    }

    fn on_tick(&mut self) -> bool {
        self.link.tick();
        let now = mk_uptime_ms();
        self.model.look_keep(now);
        let up = self.link.start().map_or(true, |s| s.phase == crate::model::start::Phase::Up);
        self.model.note_link(now, up);
        let again = self.link.start().and_then(|s| s.again_in(now)).map(|ms| (ms + 999) / 1000);
        let counted = again != self.again_s;
        self.again_s = again;
        self.follow_start() | self.pump() | counted
    }

    fn tick_interval_ms(&self) -> i64 {
        TICK_MS
    }

    /// Kept chats go to the disk whole before the window closes, as the
    /// core ends with it; the window closes whatever the box answers.
    fn close_requested(&mut self) -> bool {
        if let Some(ask) = self.model.closing() {
            let _ = crate::serve::boxcall::box_call(&ask);
        }
        true
    }
}
