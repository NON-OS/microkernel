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
//! How people look: skin and hair by a seed, and every face of a body lit
//! by how it is turned to the moon, so a person turning in the street
//! shades as they turn.

use super::raster::Surface;
use super::trig::{cos, sin, ONE};
use crate::render::frame::shade;

/// Skin and hair, chosen by the seed of a person.
const SKIN: [u32; 5] = [0xFFF0_D0B8, 0xFFE0_B090, 0xFFC0_8C64, 0xFF8E_5E3C, 0xFF6A_4430];
const HAIR: [u32; 5] = [0xFF22_1A16, 0xFF5A_3A22, 0xFFC8_A050, 0xFF8A_3A1E, 0xFF9A_9898];

pub fn skin(seed: u32) -> u32 {
    SKIN[(seed / 3) as usize % SKIN.len()]
}

pub fn hair(seed: u32) -> u32 {
    HAIR[seed as usize % HAIR.len()]
}

/// The light on face `f` of a box turned to `yaw` (back, left, front,
/// right), of 256: the moon stands to the north-west.
pub fn light(f: usize, yaw: i32) -> u32 {
    let (s, c) = (sin(yaw), cos(yaw));
    let (nx, nz) = [(0, -1), (1, 0), (0, 1), (-1, 0)][f % 4];
    let (wx, wz) = (nx * c + nz * s, nz * c - nx * s);
    let toward = (-wx * 3 - wz * 4) / 5;
    (150 + 106 * toward.max(0) / ONE) as u32
}

/// A surface seen in `k` of 256 of the light.
pub struct Shaded<'a>(pub &'a dyn Surface, pub u32);

impl Surface for Shaded<'_> {
    fn at(&self, u: i64, v: i64) -> u32 {
        shade(self.0.at(u, v), self.1)
    }

    fn varies(&self) -> bool {
        self.0.varies()
    }
}
