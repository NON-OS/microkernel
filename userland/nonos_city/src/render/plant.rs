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
//! The power plant: the engine load, or the machine until an engine
//! reports. Its glow and its smoke follow the load; at the brownout line
//! the scene dims the whole city (scene.rs).

use super::frame::Frame;
use super::hall::block_box;
use super::iso::Camera;
use super::palette::*;
use crate::world::layout::{block_origin, PLANT_BLOCK};
use crate::world::City;

/// The load, in permille, at and above which the city browns out.
pub const BROWNOUT: u16 = 950;

pub fn draw(f: &mut Frame, cam: &Camera, city: &City, now: u64) {
    let hw = cam.hw;
    let load = city.power.load_permille as i32;
    let (bx, by) = block_origin(PLANT_BLOCK);
    let (gx, gy) = cam.centre(bx + 3, by + 3);
    let glow = (load * 160 / 1000) as u32;
    let r = hw * 3;
    for dy in -r / 2..r / 2 {
        for dx in -r..r {
            if dx.abs() / 2 + dy.abs() < r / 2 {
                f.blend(gx + dx, gy + dy, PLANT_GLOW, glow);
            }
        }
    }
    block_box(f, cam, PLANT_BLOCK, (2, 4), hw / 4, hw * 3, PLANT);
    block_box(f, cam, PLANT_BLOCK, (4, 2), hw / 4, hw * 3, PLANT);
    block_box(f, cam, PLANT_BLOCK, (3, 3), hw * 3 / 2, hw * 3 / 2, PLANT);
    let puffs = (load / 250) as u64;
    for (k, (tx, ty)) in [(2, 4), (4, 2)].into_iter().enumerate() {
        let (x, y) = cam.centre(bx + tx, by + ty);
        for i in 0..puffs {
            let phase = ((now + i * 450 + k as u64 * 200) % 1800) as i32;
            let rise = phase * hw * 2 / 1800;
            let alpha = (220 - phase * 220 / 1800) as u32;
            f.blend(x + rise / 3, y - hw * 3 - rise, SMOKE, alpha);
            f.blend(x + rise / 3 + 1, y - hw * 3 - rise, SMOKE, alpha);
        }
    }
}
