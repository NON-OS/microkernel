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
//! What the display remembers between frames, and what the time slider is
//! handed each frame.

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use nonos_city::recorder::{Bounds, Playhead};
use nonos_city::world::work::Work;
use nonos_city::world::Checked;

use crate::city::fault::Faults;
use crate::city::mode::Mode;

pub struct Hud {
    pub mode: Mode,
    pub legend: bool,
    /// The art direction shown, by name (looks.rs).
    pub look: &'static str,
    pub picked: usize,
    /// The recordings listed and the one picked, while the list is open.
    pub recordings: Option<(Vec<String>, usize)>,
    /// The receipt picked while the receipt panel is open.
    pub receipt: Option<usize>,
    /// Whether the proof panel is open.
    pub proofs: bool,
    /// What a receipt checker reported, by receipt id. A receipt with no
    /// report here shows every link as not checked.
    pub checks: BTreeMap<[u8; 32], Checked>,
    /// The recording being replayed, by file name.
    pub replaying: Option<String>,
    /// In Street: whether the picked agent is within the reach of the user,
    /// and whether the user stands on the plaza of the town hall.
    pub near: bool,
    pub at_hall: bool,
    /// What went wrong last, shown until it is old.
    pub faults: Faults,
    /// The page of panels shown where they do not all fit (room.rs), turned
    /// by Page Down and Page Up, counted round the pages there are.
    pub page: i32,
    /// The sheet of the proofs or the receipt shown where the panel lays its
    /// rows in more lines than the window holds (stacked.rs), turned by
    /// Page Down and Page Up while one of them is open.
    pub sheet: i32,
}

/// What the time slider shows: the playhead, the bounds of the tape, and what
/// is on the tape.
pub struct Slider<'a> {
    pub playhead: Playhead,
    pub bounds: Bounds,
    pub label: &'a str,
}

/// The mode a recording opens on: Work when it holds work to show, a goal or
/// a crew; else Watch, the city itself, so a recording of builds alone opens on
/// its streets and not on a Work page with nothing on it.
pub fn opens_on(work: &Work) -> Mode {
    if work.goal.is_some() || !work.crew.is_empty() {
        Mode::Work
    } else {
        Mode::Watch
    }
}

impl Hud {
    pub fn new() -> Hud {
        Hud {
            mode: Mode::Work,
            legend: false,
            look: "",
            picked: 0,
            recordings: None,
            receipt: None,
            proofs: false,
            checks: BTreeMap::new(),
            replaying: None,
            near: false,
            at_hall: false,
            faults: Faults::default(),
            page: 0,
            sheet: 0,
        }
    }

    /// Moves the picked agent by `by`, kept among `agents`.
    pub fn pick(&mut self, by: i32, agents: usize) {
        let last = agents.saturating_sub(1) as i64;
        self.picked = (self.picked as i64 + by as i64).clamp(0, last) as usize;
    }
}

impl Default for Hud {
    fn default() -> Hud {
        Hud::new()
    }
}
