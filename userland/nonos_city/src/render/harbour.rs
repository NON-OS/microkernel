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
//! The harbour: each finished build is a ship. A sealed container rides a
//! build with a signed receipt, a plain one a build without, an ember one a
//! build that failed. A new ship sails in to its berth.

use super::frame::{shade, Frame};
use super::iso::Camera;
use super::palette::*;
use super::prism::{prism, Blank, Prism};
use crate::world::layout::{block_origin, HARBOUR_BLOCK, PLOTS};
use crate::world::City;

pub const SAIL_MS: u64 = 1200;

pub fn draw(f: &mut Frame, cam: &Camera, city: &City, now: u64) {
    let hw = cam.hw;
    let (bx, by) = block_origin(HARBOUR_BLOCK);
    let per_row = PLOTS as usize - 1;
    for (i, ship) in city.ships.iter().enumerate().rev() {
        let berth = (city.ships.len() - 1 - i) as i32;
        let row = berth / per_row as i32;
        let (x, y) = cam.centre(bx + 1 + berth % per_row as i32, by + 1 + row * 3);
        let left = SAIL_MS.saturating_sub(now.saturating_sub(ship.t_ms)) as i32;
        let x = x - left * hw * 3 / SAIL_MS as i32;
        let y = y + left * hw * 3 / 2 / SAIL_MS as i32;
        let hull = Prism {
            cx: x,
            cy: y,
            a: hw * 2 / 3,
            h: hw / 4 + 1,
            top: HULL,
            left: shade(HULL, 200),
            right: shade(HULL, 150),
        };
        prism(f, &hull, &Blank);
        let cargo = match (ship.ok, ship.sealed) {
            (false, _) => EMBER,
            (true, true) => SEALED,
            (true, false) => PLANT,
        };
        let crate_box = Prism {
            cx: x,
            cy: y - hull.h,
            a: hw / 3,
            h: hw / 3 + 1,
            top: cargo,
            left: shade(cargo, 200),
            right: shade(cargo, 150),
        };
        prism(f, &crate_box, &Blank);
    }
}
