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
//! Who is in the street and where: every agent where its records put it,
//! at the door of the file it writes or in the line on the square of the hall,
//! running from one door to the next after an edit sends it on; and the
//! owner, who walks where the keys take them.

use alloc::vec::Vec;
use nonos_city::City;

use super::street::Street;

/// How fast an agent runs, in street pixels a second, and the shortest
/// and longest a run between doors takes.
pub const RUN: i64 = 150;
pub const QUICKEST_MS: i64 = 500;
pub const LONGEST_MS: i64 = 9000;

/// An agent in the street at a moment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Figure {
    pub x: i64,
    pub west: bool,
    pub running: bool,
    /// Its place in the city list of agents.
    pub agent: usize,
}

/// Every agent at `now`.
pub fn agents(city: &City, street: &Street, now: u64) -> Vec<Figure> {
    let mut out = Vec::with_capacity(city.agents.len());
    for (i, a) in city.agents.iter().enumerate() {
        let (from, to) = (street.spot(a.from, a.id), street.spot(a.building, a.id));
        let d = to - from;
        let took = (d.abs() * 1000 / RUN).clamp(QUICKEST_MS, LONGEST_MS);
        let since = now.saturating_sub(a.moved_ms) as i64;
        let f = if since < took && !a.halted && d != 0 {
            Figure { x: from + d * since / took, west: d < 0, running: true, agent: i }
        } else {
            Figure { x: to, west: a.id % 2 == 1, running: false, agent: i }
        };
        out.push(f);
    }
    out
}

/// How near an agent must be, in street pixels, for the owner to speak
/// to it: two strides.
pub const REACH: i64 = 28;

/// The agent nearest the owner within REACH, by its place in the list.
pub fn within_reach(figs: &[Figure], owner: &Owner) -> Option<usize> {
    figs.iter()
        .map(|f| ((f.x - owner.at()).abs(), f.agent))
        .filter(|&(d, _)| d <= REACH)
        .min()
        .map(|(_, i)| i)
}

/// The owner on foot: where they stand in sixteenths of a street pixel,
/// which way they face, and whether their last step went anywhere.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Owner {
    pub x: i64,
    pub west: bool,
    pub moving: bool,
}

/// Where the owner first stands: on the square of the hall, facing the city.
pub const START: i64 = 260 * 16;

impl Owner {
    pub fn new() -> Owner {
        Owner { x: START, west: false, moving: false }
    }

    /// Their street pixel.
    pub fn at(&self) -> i64 {
        self.x / 16
    }

    /// The owner after `by` sixteenths east (west if less than nought),
    /// kept on the street.
    pub fn step(self, by: i64, street: &Street) -> Owner {
        let x = (self.x + by).clamp(8 * 16, (street.len - 8).max(9) * 16);
        Owner { x, west: if by == 0 { self.west } else { by < 0 }, moving: x != self.x }
    }
}

impl Default for Owner {
    fn default() -> Owner {
        Owner::new()
    }
}
