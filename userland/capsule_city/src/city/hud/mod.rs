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
//! The heads-up display over the city: the mode, the numbers, the keys, and
//! what the mode in play shows.

mod agents;
mod legend;
mod numbers;
mod spectate;
mod style;
mod top;

use nonos_app_skeleton::PaintBuffer;
use nonos_city::{City, Stats};

use super::mode::Mode;
pub use style::{MARGIN, MUTED, SMALL};

pub struct Hud {
    pub mode: Mode,
    pub legend: bool,
    pub picked: usize,
}

impl Hud {
    pub fn new() -> Hud {
        Hud { mode: Mode::Watch, legend: false, picked: 0 }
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

pub fn paint(fb: &mut PaintBuffer, hud: &Hud, stats: &Stats, city: &City) {
    top::paint(fb, hud.mode);
    numbers::paint(fb, stats);
    match hud.mode {
        Mode::Watch => {}
        Mode::Command => agents::paint(fb, city, hud.picked),
        Mode::Spectate => spectate::paint(fb, city),
    }
    if hud.legend {
        legend::paint(fb);
    }
    let keys = "W Watch   C Command   S Spectate   L Legend   Esc Close";
    let y = fb.height.saturating_sub(MARGIN + 14) as i32;
    fb.text_ttf(MARGIN as i32, y, keys, MUTED, SMALL);
}
