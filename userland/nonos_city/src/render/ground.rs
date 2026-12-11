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
//! The ground: sky behind, then each block as a road-ringed diamond of
//! plots; the block of the harbour is water and the Hall and the plazas of Agora.

use super::frame::{mix, Frame};
use super::iso::Camera;
use super::palette::*;
use super::prism::diamond;
use crate::world::layout::{block_origin, AGORA_BLOCK, BLOCK, HALL_BLOCK, HARBOUR_BLOCK, PLOTS};

/// A diamond `n` tiles on a side whose north corner is tile (tx, ty).
pub fn tiles(f: &mut Frame, cam: &Camera, tx: i32, ty: i32, n: i32, c: u32) {
    let (x, y) = cam.corner(tx, ty);
    diamond(f, x, y + n * cam.hw / 2, n * cam.hw, c);
}

/// The sky, a vertical gradient in 16 bands.
pub fn sky(f: &mut Frame) {
    let h = f.height().max(1);
    let w = f.width();
    for y in 0..h {
        let band = (y * 16 / h) as u32;
        f.hspan(y, 0, w, mix(SKY_TOP, SKY_LOW, band * 16));
    }
}

pub fn ground(f: &mut Frame, cam: &Camera, blocks: u32) {
    for b in 0..blocks {
        let (bx, by) = block_origin(b);
        tiles(f, cam, bx, by, BLOCK, ROAD);
        let plots = match b {
            HARBOUR_BLOCK => WATER,
            HALL_BLOCK | AGORA_BLOCK => PLAZA,
            _ => GROUND,
        };
        tiles(f, cam, bx, by, PLOTS, plots);
        if b == HARBOUR_BLOCK {
            glints(f, cam, bx, by);
        }
    }
}

/// A few fixed highlights on the water, one per plot row.
fn glints(f: &mut Frame, cam: &Camera, bx: i32, by: i32) {
    for i in 0..PLOTS {
        let (x, y) = cam.centre(bx + i, by + (i * 3) % PLOTS);
        f.hspan(y, x - cam.hw / 3, x + cam.hw / 3, WATER_GLINT);
    }
}
