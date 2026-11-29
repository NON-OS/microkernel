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

//! The world's few words: a single `[E]` over the place the player stands
//! at, with what the place is for in a word, and the keeper's greeting
//! while the player is within talking distance. Nothing else is labelled.

use crate::spot::{near, place, what, Spot};
use crate::street::{camera, ground, KEEPER};
use crate::Renderer;

const CYAN: [u8; 3] = [90, 220, 220];
const AMBER: [u8; 3] = [240, 196, 146];
/// How near the player must come for the keeper to speak, in pixels.
const TALK: f32 = 72.0;

/// How tall each place's things stand over the ground, in pixels.
fn height(s: Spot) -> i64 {
    match s {
        Spot::Console => 56,
        Spot::Sign => 106,
        Spot::Door => 60,
        Spot::Book => 82,
        Spot::Stall => 92,
        Spot::Board => 96,
    }
}

impl Renderer {
    /// The place the player stands at, if any: the nearest in reach.
    pub fn spot(&self) -> Option<Spot> {
        near(self.hero.x)
    }

    pub fn at_console(&self) -> bool {
        self.spot() == Some(Spot::Console)
    }

    /// The cell the console's screen is drawn at, where stepping in starts.
    pub fn console_cell(&self) -> (usize, usize) {
        let (cam, g) = (camera(self.hero.x, self.cols), ground(self.rows * 2));
        let x = (place(Spot::Console) as i64 - cam).clamp(0, self.cols.max(1) as i64 - 1);
        let y = ((g - 40) / 2).clamp(0, self.rows.max(1) as i64 - 1);
        (x as usize, y as usize)
    }

    pub(crate) fn draw_hint(&mut self, cam: i64, g: i64) {
        if (self.hero.x - KEEPER).abs() < TALK {
            let words: &[u8] = match self.spot() {
                Some(Spot::Stall) => b"\"All of it signed. Have a look.\"",
                _ => b"\"Evening, wanderer.\"",
            };
            self.print(KEEPER as i64 - cam, g - 86, words, AMBER);
        }
        if let Some(s) = self.spot() {
            // Under the window's top edge when the place stands taller.
            let words = [&b"[E] "[..], what(s)].concat();
            self.print(place(s) as i64 - cam, (g - height(s) - 7).max(1), &words, CYAN);
        }
    }
}
