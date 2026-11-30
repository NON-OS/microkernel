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

//! The places on the street the player can use, and which is in reach.

/// How near the player must stand to a place to use it, in pixels.
const REACH: f32 = 22.0;

/// A place in the world the player can use.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Spot {
    Console,
    Sign,
    /// The almanac of commands, on the scrolling banner's box.
    Book,
    /// The market stall, where the keeper is.
    Stall,
    /// The jobs board, east of the market: the console's jobs.
    Board,
    /// The hotel's door, through which the machine's apps open.
    Door,
}

pub const SPOTS: [Spot; 6] =
    [Spot::Console, Spot::Sign, Spot::Door, Spot::Book, Spot::Stall, Spot::Board];

/// Where along the street a place stands.
pub fn place(s: Spot) -> f32 {
    match s {
        Spot::Console => 64.0,
        Spot::Sign => 200.0,
        Spot::Door => 360.0,
        Spot::Book => 470.0,
        Spot::Stall => 716.0,
        Spot::Board => 850.0,
    }
}

/// What a place is for, in a word, as its hint names it.
pub fn what(s: Spot) -> &'static [u8] {
    match s {
        Spot::Console => b"SHELL",
        Spot::Sign => b"MACHINE",
        Spot::Door => b"APPS",
        Spot::Book => b"COMMANDS",
        Spot::Stall => b"MARKET",
        Spot::Board => b"JOBS",
    }
}

/// The place in reach of `x`, if any: the nearest.
pub fn near(x: f32) -> Option<Spot> {
    let far = |s: &Spot| (place(*s) - x).abs();
    let best = SPOTS.into_iter().min_by(|a, b| far(a).total_cmp(&far(b)))?;
    (far(&best) < REACH).then_some(best)
}
