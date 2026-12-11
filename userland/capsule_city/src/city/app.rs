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
//! The window of the city: it senses the machine once a second into its own log,
//! folds what was written into the city, and draws a frame on every tick,
//! the heads-up display over it.

use nonos_app_skeleton::{App, AppManifest, EventOutcome, InputEvent, InputKind, PaintBuffer};
use nonos_city::{Follow, Frame, Renderer, Stats};
use nonos_eventlog::{LogHeader, LogWriter};
use nonos_libc::crypto_random;

use super::clock::Clock;
use super::hud::{self, Hud};
use super::look::Eyes;
use super::mode::{on_key, Action};

/// How often the machine is looked at, in log milliseconds.
pub const LOOK_EVERY_MS: u64 = 1000;

pub struct CityApp {
    pub(super) log: LogWriter,
    pub(super) follow: Follow,
    eyes: Eyes,
    renderer: Renderer,
    clock: Clock,
    pub(super) hud: Hud,
    last_look: Option<u64>,
    pub(super) now: u64,
}

impl CityApp {
    pub fn new() -> CityApp {
        let (clock, wall) = Clock::start();
        let mut log_id = [0u8; 16];
        crypto_random(log_id.as_mut_ptr(), log_id.len());
        let log = LogWriter::new(LogHeader { log_id, start_ms: wall });
        CityApp {
            log,
            follow: Follow::new(),
            eyes: Eyes::new(),
            renderer: Renderer::new(),
            clock,
            hud: Hud::new(),
            last_look: None,
            now: 0,
        }
    }

    fn look(&mut self) {
        // A record the log refuses ends this look; the next one tries again.
        let _ = self.eyes.look(&mut self.log, self.now);
        let _ = self.follow.catch_up(self.log.bytes());
        self.last_look = Some(self.now);
    }
}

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
        true
    }

    fn on_event(&mut self, event: InputEvent) -> EventOutcome {
        if event.kind != InputKind::KeyDown {
            return EventOutcome::Idle;
        }
        match on_key(self.hud.mode, event.code) {
            Action::Nothing => return EventOutcome::Idle,
            Action::Close => return EventOutcome::Close,
            Action::Switch(mode) => self.hud.mode = mode,
            Action::Legend => self.hud.legend = !self.hud.legend,
            Action::Pick(by) => self.hud.pick(by, self.follow.city.agents.len()),
            Action::Toggle => super::command::toggle(self),
        }
        EventOutcome::Repaint
    }

    fn paint(&mut self, fb: &mut PaintBuffer) {
        let (w, h, stride) = (fb.width, fb.height, fb.stride_words as usize);
        if let Some(mut frame) = Frame::new(fb.pixels, stride, w, h) {
            self.renderer.render(&self.follow.city, self.now, &mut frame);
        }
        let stats = Stats::of(&self.follow.city);
        hud::paint(fb, &self.hud, &stats, &self.follow.city);
    }
}

impl Default for CityApp {
    fn default() -> CityApp {
        CityApp::new()
    }
}
