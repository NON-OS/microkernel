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

use nonos_city::{City, Tape};
use nonos_eventlog::{LogHeader, LogWriter};
use nonos_libc::random_fill;

use super::agora::Square;
use super::clock::Clock;
use super::fault::Fault;
use super::feet::Feet;
use super::hud::Hud;
use super::look::Eyes;
use super::recordings::Replay;
use super::store::Store;
use super::timeline::Timeline;
use city_scene::Scene;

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
    /// When the replay was last read again to follow its file (recordings::follow_tick).
    pub(super) followed_at: u64,
    pub(super) square: Square,
    pub(super) eyes: Eyes,
    /// The art direction shown, and the renderers behind each.
    pub(super) look: super::looks::Look,
    /// The look last said painted on the serial line (look_lines.rs).
    pub(super) look_said: Option<super::looks::Look>,
    /// The art direction, an index into CITY_THEMES (`looks` grades in it),
    /// and the one last said painted.
    pub(super) theme: usize,
    pub(super) theme_said: Option<usize>,
    pub(super) looks: super::looks::Looks,
    /// The user on foot in Street, and the street they walk, drawn in the
    /// the art of the terminal.
    pub(super) feet: Feet,
    /// The street drawn in its art, made after the first frame (`scene`):
    /// decoding the art takes long, and the HUD opens on Work, not Street.
    pub(super) scene: Option<Scene>,
    pub(super) clock: Clock,
    pub(super) last_look: Option<u64>,
    pub(super) now: u64,
    /// The clock decoration is drawn at (deco.rs), whether Z holds it
    /// still, and whether it last said it moves (look_lines.rs).
    pub(super) deco: u64,
    pub(super) still: bool,
    pub(super) motion_said: Option<bool>,
    /// The heap lines said (heap_say.rs).
    pub(super) heap_said: super::heap_say::HeapSay,
    /// The close that found the save refused, so the next close closes.
    pub(super) close_refused: bool,
}

pub fn new_id() -> [u8; 16] {
    let mut id = [0u8; 16];
    random_fill(&mut id[..]);
    id
}

impl CityApp {
    pub fn new() -> CityApp {
        let (clock, wall) = Clock::start();
        let mut app = CityApp {
            log: LogWriter::new(LogHeader { log_id: new_id(), start_ms: wall }),
            tape: Tape::new(City::new(), 0),
            timeline: Timeline::new(),
            hud: Hud::new(),
            store: Store::new(),
            replay: None,
            followed_at: 0,
            square: Square::new(),
            eyes: Eyes::new(),
            look: super::looks::Look::Ascii,
            look_said: None,
            theme: 0,
            theme_said: None,
            looks: super::looks::Looks::default(),
            feet: Feet::new(),
            scene: None,
            clock,
            last_look: None,
            now: 0,
            deco: 0,
            still: false,
            motion_said: None,
            heap_said: Default::default(),
            close_refused: false,
        };
        app.hud.look = app.look.name();
        match super::frametime::recorded() {
            Some(Ok((replay, timeline))) => {
                app.hud.mode = super::hud::opens_on(&replay.tape.head().work);
                app.hud.replaying = Some(replay.name.clone());
                app.replay = Some((replay, timeline));
            }
            Some(Err(why)) => app.hud.faults.raise(0, Fault::Recordings(why)),
            None => {}
        }
        app
    }
}

impl CityApp {
    /// The street, its art decoded the first time it is asked for: once the
    /// first frame is up (App::after_first_frame), or sooner if asked.
    pub(super) fn scene(&mut self) -> &mut Scene {
        self.scene.get_or_insert_with(Scene::new)
    }
}

impl Default for CityApp {
    fn default() -> CityApp {
        CityApp::new()
    }
}
