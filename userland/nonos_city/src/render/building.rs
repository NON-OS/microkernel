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
//! The building of a file: as tall as its lines, rising when first written, lit
//! by the tests of its task, cracked and smoking while they fail, and in
//! scaffolding with its agent on it while it is being written.

use super::frame::Frame;
use super::iso::Camera;
use super::material::{hazed, of_block};
use super::palette::*;
use super::prism::{eave, Prism};
use super::tower::{tower, Windows};
use crate::world::layout::block_origin;
use crate::world::{Agent, Building, City};

/// How long a new building takes to rise, and how long scaffolding stays
/// after the last write once no agent is on it.
pub const RISE_MS: u64 = 900;
pub const SCAFFOLD_MS: u64 = 1500;
pub const MAX_FLOORS: i32 = 30;

/// A deterministic scramble of a few integers, for which windows are lit.
pub fn scramble(a: u32, b: u32, c: u32) -> u32 {
    let mut x =
        a.wrapping_mul(0x9E37_79B9) ^ b.wrapping_mul(0x85EB_CA6B) ^ c.wrapping_mul(0xC2B2_AE35);
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^ (x >> 12)
}

/// Floors for a file of `lines`: one, then one more for each step of a
/// square root, so a long file stands tall without towering over all.
pub fn floors(lines: u64) -> i32 {
    let mut n = 0u64;
    while (n + 1) * (n + 1) * 2 <= lines {
        n += 1;
    }
    (1 + n as i32).min(MAX_FLOORS)
}

pub fn floor_px(cam: &Camera) -> i32 {
    (cam.hw * 3 / 8).max(2)
}

/// The footprint of the building middle on screen and its half width, which
/// varies a little by building so a block is not a grid of equal boxes.
pub fn base(cam: &Camera, city: &City, id: usize) -> (i32, i32, i32) {
    let b = &city.buildings[id];
    let (bx, by) = block_origin(city.districts[b.district].block);
    let (x, y) = cam.centre(bx + b.tile.0, by + b.tile.1);
    let a = cam.hw * (60 + (scramble(id as u32, 77, 5) % 26) as i32) / 100;
    (x, y, a.max(1))
}

/// The pixels of the building risen at `now`.
pub fn shown(cam: &Camera, b: &Building, now: u64) -> i32 {
    let age = now.saturating_sub(b.born_ms).min(RISE_MS) as i32;
    (floors(b.lines) * floor_px(cam) * age / RISE_MS as i32).max(1)
}

/// Draws building `id` at `now`, its windows at `light` of 256 and its
/// walls through `haze` of 256 of night air.
pub fn draw(
    f: &mut Frame,
    cam: &Camera,
    city: &City,
    id: usize,
    (now, deco): (u64, u64),
    (light, haze): (u32, u32),
) {
    let b = &city.buildings[id];
    let (cx, cy, a) = base(cam, city, id);
    let n = floors(b.lines);
    let h = shown(cam, b, now);
    let task = city.tasks.get(&b.task).filter(|t| t.tested_ms.is_some());
    let of_256 = task.map(|t| (t.passed * 256).checked_div(t.passed + t.failed).unwrap_or(0));
    let m = hazed(of_block(city.districts[b.district].block), haze);
    let w = Windows {
        id: id as u32,
        fp: floor_px(cam),
        of_256,
        light,
        m,
        below: 0,
        tier_floors: n,
        floors: n,
    };
    tower(f, (cx, cy, a), n, h, w);
    let p = Prism { cx, cy, a, h, top: 0, left: 0, right: 0 };
    if task.is_some_and(|t| t.failed > 0) {
        super::damage::cracks(f, &p, id as u32);
        super::damage::smoke(f, &p, deco, id as u32);
    }
    let on_it = |a: &&Agent| a.building == Some(id) && !a.halted;
    let worked = city.agents.iter().any(|a| on_it(&a));
    if worked || now.saturating_sub(b.edited_ms) < SCAFFOLD_MS {
        super::scaffold::scaffold(f, &p);
        for (k, a) in city.agents.iter().filter(on_it).enumerate() {
            let climb = ((deco / 90) as i32 + a.id as i32 * 7 + k as i32 * 5) % p.h.max(1);
            let x = cx - p.a - 2 + k as i32 * 3;
            super::figure::figure(f, x, eave(&p, -p.a) + p.h - climb, cam.hw, agent(a.id));
        }
    }
}
