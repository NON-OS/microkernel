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
//! The owner on foot in Street: which walking keys are held, and each
//! tick step from them, so walking lasts as long as a key is down and
//! keeps one pace at any frame rate; and the owner taken to stand just
//! behind an agent. Up, Down, W and S are held too, so they never switch
//! the mode under a walking owner.

use city_scene::people::{Figure, Owner};
use city_scene::street::Street;
use nonos_app_skeleton::{KEY_DOWN, KEY_LEFT, KEY_RIGHT, KEY_UP};

/// Street pixels a second on foot, and how far behind an agent Tab puts
/// the owner.
pub const PACE: i64 = 120;
pub const BEHIND: i64 = 34;

/// The longest gap between ticks a step makes up for.
const MAX_DT: u64 = 100;

pub struct Feet {
    pub owner: Owner,
    /// West, east.
    held: [bool; 2],
    last: Option<u64>,
    /// What a step fell short of a sixteenth by, in thousandths, carried
    /// to the next so the pace holds at any tick rate.
    carry: i64,
}

impl Feet {
    pub fn new() -> Feet {
        Feet { owner: Owner::new(), held: [false; 2], last: None, carry: 0 }
    }

    /// Takes a walking key going down or up; false for any other key.
    pub fn key(&mut self, code: u32, down: bool) -> bool {
        let letter = char::from_u32(code).map(|c| c.to_ascii_lowercase());
        match (code, letter) {
            (KEY_LEFT, _) | (_, Some('a')) => self.held[0] = down,
            (KEY_RIGHT, _) | (_, Some('d')) => self.held[1] = down,
            (KEY_UP | KEY_DOWN, _) | (_, Some('w' | 's')) => {}
            _ => return false,
        }
        true
    }

    /// Lets go of every key, as when Street is left with one still down.
    pub fn release(&mut self) {
        self.held = [false; 2];
        (self.last, self.carry) = (None, 0);
    }

    /// Moves the owner along `street` for the time since the last tick.
    pub fn tick(&mut self, street: &Street, now: u64) {
        let dt = self.last.map_or(0, |t| now.saturating_sub(t).min(MAX_DT)) as i64;
        self.last = Some(now);
        let [west, east] = self.held.map(i64::from);
        let go = (east - west) * PACE * 16 * dt + self.carry;
        self.carry = go % 1000;
        self.owner = self.owner.step(go / 1000, street);
    }

    /// Takes the owner to stand just behind `f`, facing its way.
    pub fn beside(&mut self, f: &Figure) {
        let back = if f.west { BEHIND } else { -BEHIND };
        self.owner = Owner { x: (f.x + back) * 16, west: f.west, moving: false };
    }
}

impl Default for Feet {
    fn default() -> Feet {
        Feet::new()
    }
}
