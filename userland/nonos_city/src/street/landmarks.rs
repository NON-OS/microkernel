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
//! The landmarks at street scale: the town hall on its podium under a
//! dome, the cooling towers of the power plant glowing with the load, the kernel
//! quarter pods for every running capsule, and the lighthouse of the harbour.

use super::camera::Camera;
use super::draw::{obox, OBox};
use super::glow::project_glow;
use super::place::{plot_centre, TILE};
use super::raster::Surface;
use super::surface::{by_night, Flat};
use super::target::Target;
use super::trig::{v3, V3};
use crate::render::light::{face, LEFT, RIGHT, ROOF};
use crate::render::palette::*;
use crate::render::plant::core;
use crate::world::layout::{plot_wrapped, HALL_BLOCK, HARBOUR_BLOCK, KERNEL_BLOCK, PLANT_BLOCK};
use crate::world::City;

fn solid(t: &mut Target, cam: &Camera, base: V3, half: i64, h: i64, c: u32) {
    let lit = |k| Flat(by_night(face(c, k)));
    let (l, r, top) = (lit(LEFT), lit(RIGHT), lit(ROOF));
    let walls: [&dyn Surface; 4] = [&r, &l, &l, &r];
    obox(t, cam, &OBox { base, hx: half, hz: half, h, yaw: 0 }, walls, &top);
}

/// The landmarks' bodies, drawn with everything else that is solid.
pub fn solids(t: &mut Target, cam: &Camera, city: &City) {
    let hall = plot_centre(HALL_BLOCK, (3, 3));
    solid(t, cam, hall, TILE * 5 / 4, 260, 0xFF9A_9088);
    solid(t, cam, hall.plus(v3(0, 260, 0)), TILE, 2600, HALL);
    solid(t, cam, hall.plus(v3(0, 2860, 0)), TILE * 9 / 16, 900, 0xFF6A_8C9A);
    for p in [(2, 4), (4, 2)] {
        let at = plot_centre(PLANT_BLOCK, p);
        solid(t, cam, at, TILE * 2 / 5, 7000, 0xFFB0_ACA4);
    }
    for c in city.capsules.iter().filter(|c| c.exited_ms.is_none()) {
        let at = plot_centre(KERNEL_BLOCK, plot_wrapped(c.plot));
        solid(t, cam, at, TILE / 4, 700, 0xFF3A_4A5C);
    }
    let light = plot_centre(HARBOUR_BLOCK, (6, 6));
    for k in 0..6 {
        let c = if k % 2 == 0 { 0xFFE8_E4DC } else { 0xFFC0_3A30 };
        solid(t, cam, light.plus(v3(0, k * 700, 0)), 260 - k * 12, 700, c);
    }
}

/// The landmarks' lights: the lantern of the hall, the cooling towers glowing
/// with the load, each running capsule pod, and the lighthouse beam.
pub fn lights(t: &mut Target, cam: &Camera, city: &City) {
    let hall = plot_centre(HALL_BLOCK, (3, 3));
    project_glow(t, cam, hall.plus(v3(0, 3900, 0)), 260, GOLD, 220);
    let load = city.power.load_permille as u32;
    for p in [(2, 4), (4, 2)] {
        let at = plot_centre(PLANT_BLOCK, p).plus(v3(0, 7000, 0));
        project_glow(t, cam, at, 1400, core(load), 60 + load * 120 / 1000);
    }
    for c in city.capsules.iter().filter(|c| c.exited_ms.is_none()) {
        let at = plot_centre(KERNEL_BLOCK, plot_wrapped(c.plot));
        project_glow(t, cam, at.plus(v3(0, 760, 0)), 420, KERNEL, 200);
    }
    let light = plot_centre(HARBOUR_BLOCK, (6, 6));
    project_glow(t, cam, light.plus(v3(0, 4400, 0)), 2000, 0xFFFF_F0C0, 110);
}
