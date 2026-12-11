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

//! The street: one walk along a catwalk past the towers, x in the city
//! pixels from its west end, where things stand on it, and what the
//! camera shows of it.

/// The length of the city in pixels: the towers' width.
pub const CITY: f32 = 1040.0;
/// Where the player first stands: a few steps east of the console.
pub const START: f32 = 112.0;
/// Where the keeper of the market stands, west of its stall.
pub const KEEPER: f32 = 664.0;
/// The street lights: where each stands, its look, and the way of the
/// network traffic that lights it (0 in, 1 out).
pub const LAMPS_AT: [(f32, usize, usize); 3] = [(270.0, 1, 0), (560.0, 2, 1), (985.0, 3, 0)];

/// The row the feet stand on. Leave a quarter of the picture below the
/// catwalk, with at least one pixel and at most 24. An empty picture uses zero.
pub fn ground(h: usize) -> i64 {
    h.saturating_sub((h / 4).clamp(1, 24)) as i64
}

/// The x of the city at the left edge of the picture, the figure kept in the middle
/// and the ends of the city kept on screen; a picture wider than the city
/// centres it.
pub fn camera(x: f32, w: usize) -> i64 {
    let (w, city) = (w as i64, CITY as i64);
    if w >= city {
        return (city - w) / 2;
    }
    (x as i64 - w / 2).clamp(0, city - w)
}
