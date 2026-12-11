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
//! The window of the city. Once a second it senses the machine into its live
//! log and folds that onto its tape; on every tick it draws the moment the
//! time slider stands at, from the live tape or from a recording being
//! replayed, with the heads-up display over it.

use nonos_app_skeleton::{App, AppManifest, EventOutcome, InputEvent, InputKind, PaintBuffer};
use nonos_city::recorder::Bounds;
use nonos_city::{City, Renderer, Tape};
use nonos_eventlog::{LogHeader, LogWriter};
use nonos_libc::crypto_random;

use super::clock::Clock;
use super::hud::Hud;
use super::look::Eyes;
use super::recordings::Replay;
use super::store::Store;
use super::timeline::Timeline;

/// How often the machine is looked at, in log milliseconds.
pub const LOOK_EVERY_MS: u64 = 1000;

pub struct CityApp {
    pub(super) log: LogWriter,
    pub(super) tape: Tape,
    pub(super) timeline: Timeline,
    pub(super) hud: Hud,
    pub(super) store: Store,
    /// A recording being replayed instead of the live city, with its own
    /// slider.
    pub(super) replay: Option<(Replay, Timeline)>,
    eyes: Eyes,
    pub(super) renderer: Renderer,
    clock: Clock,
    last_look: Option<u64>,
    pub(super) now: u64,
}

pub fn new_id() -> [u8; 16] {
    let mut id = [0u8; 16];
    crypto_random(id.as_mut_ptr(), id.len());
    id
}

impl CityApp {
    pub fn new() -> CityApp {
        let (clock, wall) = Clock::start();
        CityApp {
            log: LogWriter::new(LogHeader { log_id: new_id(), start_ms: wall }),
            tape: Tape::new(City::new(), 0),
            timeline: Timeline::new(),
            hud: Hud::new(),
            store: Store::new(),
            replay: None,
            eyes: Eyes::new(),
            renderer: Renderer::new(),
            clock,
            last_look: None,
            now: 0,
        }
    }

    /// The bounds of the live tape: it ends at the present.
    pub(super) fn live_bounds(&self) -> Bounds {
        Bounds { clock: self.now, first: self.tape.span().0, end: self.now }
    }

    /// Log time in the live log: the clock less where a fork began.
    pub(super) fn log_time(&self) -> u64 {
        self.now.saturating_sub(self.tape.shift())
    }

    fn look(&mut self) {
        // A record the log refuses ends this look; the next one tries again.
        let t = self.log_time();
        let _ = self.eyes.look(&mut self.log, t);
        let _ = self.tape.catch_up(self.log.bytes());
        self.store.tend(self.log.bytes(), self.now);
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
        super::act::on_key(self, event.code)
    }

    fn paint(&mut self, fb: &mut PaintBuffer) {
        super::paint::paint(self, fb);
    }
}

impl Default for CityApp {
    fn default() -> CityApp {
        CityApp::new()
    }
}
