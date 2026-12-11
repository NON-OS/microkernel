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
//! The power plant: two cooling towers and a turbine hall round a core
//! whose light runs from cool cyan through amber to red as the load climbs,
//! the engine or, until an engine reports, the machine. Steam rises in
//! proportion. At the brownout line the scene dims the whole city.

use super::boxes::block_box;
use super::frame::{mix, Frame};
use super::iso::Camera;
use super::light::{face, LEFT};
use super::palette::*;
use super::shadow::cast;
use super::shapes::ring;
use crate::world::layout::{block_origin, PLANT_BLOCK};
use crate::world::City;

/// The load, in permille, at and above which the city browns out.
pub const BROWNOUT: u16 = 950;
const TOWERS: [(i32, i32); 2] = [(2, 4), (4, 2)];
const CONCRETE: u32 = 0xFFB0_ACA4;

/// The colour of the core at `load` permille.
pub fn core(load: u32) -> u32 {
    if load < 500 {
        mix(KERNEL, PLANT_GLOW, load * 256 / 500)
    } else {
        mix(PLANT_GLOW, EMBER, (load - 500) * 256 / 500)
    }
}

fn at(cam: &Camera, (tx, ty): (i32, i32)) -> (i32, i32) {
    let (bx, by) = block_origin(PLANT_BLOCK);
    cam.centre(bx + tx, by + ty)
}

pub fn shadows(f: &mut Frame, cam: &Camera) {
    for t in TOWERS {
        let (x, y) = at(cam, t);
        cast(f, x, y, cam.hw, cam.hw * 3);
    }
}

/// A hyperboloid tower: widest at the foot, waisted seven tenths of the
/// way up, flared a little at the lip, each row shaded across from the lit
/// side. The radius runs as a square from the waist, so the sides curve.
fn cooling_tower(f: &mut Frame, x: i32, y: i32, r: i32, h: i32, mouth: u32) {
    let waist = (h * 7 / 10).max(1);
    let (narrow, lip) = (r * 31 / 50, r * 18 / 25);
    for up in 0..=h {
        let rr = if up < waist {
            let d = (waist - up) as i64;
            narrow + ((r - narrow) as i64 * d * d / (waist as i64 * waist as i64)) as i32
        } else {
            let (d, span) = ((up - waist) as i64, (h - waist).max(1) as i64);
            narrow + ((lip - narrow) as i64 * d * d / (span * span)) as i32
        };
        for dx in -rr..rr {
            let lit = ((dx + rr) * 160 / (2 * rr).max(1)) as u32;
            f.put(x + dx, y - up, mix(face(CONCRETE, LEFT), 0xFF20_2028, lit));
        }
    }
    ring(f, x, y - h, lip, (r / 5).max(1), face(CONCRETE, 250));
    f.glow(x, y - h, lip * 2 / 3, mouth, 120, 128);
}

pub fn draw(f: &mut Frame, cam: &Camera, city: &City, now: u64) {
    let hw = cam.hw;
    let load = city.power.load_permille as u32;
    let glow = core(load);
    let (gx, gy) = at(cam, (3, 3));
    f.glow(gx, gy, hw * 4, glow, 40 + load * 120 / 1000, 128);
    let hall = block_box(f, cam, PLANT_BLOCK, (4, 4), hw * 3 / 2, hw, PLANT);
    f.glow(hall.cx, hall.cy - hall.h / 2, hw / 2, glow, 60 + load * 100 / 1000, 256);
    let reactor = block_box(f, cam, PLANT_BLOCK, (2, 2), hw, hw * 3 / 2, 0xFF7A_7E8C);
    f.glow(reactor.cx, reactor.cy - reactor.h, hw * 2 / 3, glow, 100 + load * 150 / 1000, 256);
    for (k, t) in TOWERS.into_iter().enumerate() {
        let (x, y) = at(cam, t);
        cooling_tower(f, x, y, hw, hw * 3, glow);
        steam(f, x, y - hw * 3, hw, load, now + k as u64 * 700);
    }
}

/// Plumes over the lip of a tower: one for each quarter of the load, each
/// climbing, widening and thinning over three seconds.
fn steam(f: &mut Frame, x: i32, y: i32, hw: i32, load: u32, now: u64) {
    for i in 0..(load / 250) as u64 {
        let phase = ((now + i * 750) % 3000) as i32;
        let rise = phase * hw * 3 / 3000;
        let r = hw / 2 + phase * hw / 3000;
        let alpha = (110 - phase * 110 / 3000) as u32;
        for dy in -r / 2..=r / 2 {
            for dx in -r..=r {
                if dx * dx + 4 * dy * dy < r * r {
                    f.blend(x + dx + rise / 3, y - rise + dy, 0xFFD0_D4DC, alpha);
                }
            }
        }
    }
}
