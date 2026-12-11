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
//! The owner on foot in Street: which movement keys are held, and each
//! tick stride and turn from them, so walking lasts as long as a key is
//! down and keeps the same pace at any frame rate, and the owner can be
//! taken to stand just behind an agent.

use nonos_app_skeleton::{KEY_DOWN, KEY_LEFT, KEY_RIGHT, KEY_UP};
use nonos_city::street::stride::{start, step};
use nonos_city::street::trig::TURN;
use nonos_city::street::{where_is, Walker};
use nonos_city::City;

/// World units a second on foot, and turn a second.
pub const PACE: i64 = 1600;
pub const TURN_RATE: i64 = TURN as i64 * 3 / 8;
/// How far behind an agent Tab puts the owner.
pub const BEHIND: i64 = 520;

/// The longest gap between ticks a step makes up for.
const MAX_DT: u64 = 100;

pub struct Feet {
    pub walker: Walker,
    /// Ahead, back, turn left, turn right.
    held: [bool; 4],
    last: Option<u64>,
}

impl Feet {
    pub fn new() -> Feet {
        Feet { walker: start(), held: [false; 4], last: None }
    }

    /// Takes a movement key going down or up; false for any other key.
    pub fn key(&mut self, code: u32, down: bool) -> bool {
        let letter = char::from_u32(code).map(|c| c.to_ascii_lowercase());
        let i = match (code, letter) {
            (KEY_UP, _) | (_, Some('w')) => 0,
            (KEY_DOWN, _) | (_, Some('s')) => 1,
            (KEY_LEFT, _) | (_, Some('a')) => 2,
            (KEY_RIGHT, _) | (_, Some('d')) => 3,
            _ => return false,
        };
        self.held[i] = down;
        true
    }

    /// Lets go of every key, as when Street is left with one still down.
    pub fn release(&mut self) {
        self.held = [false; 4];
        self.last = None;
    }

    /// Moves the owner for the time since the last tick. Facing south,
    /// the right hand points west, so turning right lowers the heading.
    pub fn tick(&mut self, city: &City, now: u64) {
        let dt = self.last.map_or(0, |t| now.saturating_sub(t).min(MAX_DT)) as i64;
        self.last = Some(now);
        let [ahead, back, left, right] = self.held.map(i64::from);
        let stride = (ahead - back) * PACE * dt / 1000;
        let turn = ((left - right) * TURN_RATE * dt / 1000) as i32;
        self.walker = step(city, self.walker, stride, turn);
    }

    /// Takes the owner to stand just behind agent `i`, facing where they
    /// face.
    pub fn beside(&mut self, city: &City, i: usize, now: u64) {
        let Some(agent) = city.agents.get(i) else { return };
        let (at, yaw, _) = where_is(city, agent, now);
        let w = step(city, Walker::new(at, yaw), -BEHIND, 0);
        self.walker = Walker::new(w.at, yaw);
    }
}

impl Default for Feet {
    fn default() -> Feet {
        Feet::new()
    }
}
