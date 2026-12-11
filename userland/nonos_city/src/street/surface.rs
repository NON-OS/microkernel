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
//! What faces are made of: a flat colour, and a facade, a wall in a grid of
//! windows a floor apart, each lit or dark as the tests of its task say, chosen
//! by the same scramble the map view uses so a window is lit in both.

use super::raster::Surface;
use crate::render::building::scramble;
use crate::render::frame::mix;

/// A floor height, and the width of a window bay, in world units.
pub const FLOOR: i64 = 720;
pub const BAY: i64 = 340;

pub struct Flat(pub u32);

impl Surface for Flat {
    fn at(&self, _: i64, _: i64) -> u32 {
        self.0
    }

    fn varies(&self) -> bool {
        false
    }
}

pub struct Facade {
    pub wall: u32,
    pub glass: u32,
    pub lit: u32,
    /// The building and the face, so the windows of each face differ.
    pub id: u32,
    pub face: u32,
    /// Lit windows per 256, or None while untested.
    pub share: Option<u32>,
}

impl Surface for Facade {
    fn at(&self, u: i64, v: i64) -> u32 {
        let (bay, floor) = (u.rem_euclid(BAY), v.rem_euclid(FLOOR));
        let pane = (60..BAY - 60).contains(&bay) && (190..FLOOR - 150).contains(&floor);
        if !pane {
            // A sill line under the windows of each floor gives the wall its storeys.
            return if (FLOOR - 150..FLOOR - 120).contains(&floor) {
                mix(self.wall, 0xFF00_0000, 60)
            } else {
                self.wall
            };
        }
        let cell = scramble(self.id, (u / BAY) as u32 * 4 + self.face, (v / FLOOR) as u32);
        match self.share {
            Some(s) if cell % 256 < s => self.lit,
            _ => mix(self.glass, self.wall, (floor * 64 / FLOOR) as u32),
        }
    }

    fn varies(&self) -> bool {
        true
    }
}
