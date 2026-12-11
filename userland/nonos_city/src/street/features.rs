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
//! The surfaces of a person: a face with eyes, brows and a mouth, hair or
//! the band under a hard hat, a builder high-visibility vest and a
//! the jacket of the planner open on a shirt.

use super::raster::Surface;
use crate::render::frame::mix;

const EYES: u32 = 0xFF14_1018;
const BAND: u32 = 0xFFD8_E4EC;
const SHIRT: u32 = 0xFFE8_E8F0;

/// The front of a head `w` wide: eyes, brows, a mouth, and a fringe of
/// hair unless a hard hat sits there.
pub struct Face {
    pub skin: u32,
    pub hair: u32,
    pub w: i64,
    pub hat: bool,
}

impl Surface for Face {
    fn at(&self, u: i64, v: i64) -> u32 {
        let (a, b) = (self.w * 2 / 10..self.w * 4 / 10, self.w * 6 / 10..self.w * 8 / 10);
        let eye = a.contains(&u) || b.contains(&u);
        match v {
            48.. if !self.hat => self.hair,
            40..=43 if eye => mix(self.skin, self.hair, 180),
            28..=36 if eye => EYES,
            12..=15 if (self.w * 4 / 10..self.w * 6 / 10).contains(&u) => mix(self.skin, EYES, 90),
            _ => self.skin,
        }
    }

    fn varies(&self) -> bool {
        true
    }
}

/// The back and sides of a head: hair from `from` up, skin below.
pub struct Hair {
    pub skin: u32,
    pub hair: u32,
    pub from: i64,
}

impl Surface for Hair {
    fn at(&self, _: i64, v: i64) -> u32 {
        if v >= self.from {
            self.hair
        } else {
            self.skin
        }
    }

    fn varies(&self) -> bool {
        true
    }
}

/// A torso `w` wide: a builder vest crossed by two reflective bands, or a
/// the jacket of the planner open on a shirt at the front.
pub struct Torso {
    pub c: u32,
    pub w: i64,
    pub vest: bool,
    pub front: bool,
}

impl Surface for Torso {
    fn at(&self, u: i64, v: i64) -> u32 {
        if self.vest && ((34..44).contains(&v) || (72..82).contains(&v)) {
            return BAND;
        }
        let open = (v - 40).max(0) * self.w / 300;
        if !self.vest && self.front && (u - self.w / 2).abs() < open {
            return SHIRT;
        }
        self.c
    }

    fn varies(&self) -> bool {
        true
    }
}
