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
//! by the tests of its task, cracked and smoking while they fail, in scaffolding
//! with its agent on it while it is being written.

use super::frame::Frame;
use super::iso::Camera;
use super::palette::*;
use super::prism::{eave, prism, Facade, Prism};
use crate::world::layout::block_origin;
use crate::world::{Building, City, Task};

/// How long a new building takes to rise, and how long scaffolding stays
/// after the last write once no agent is on it.
pub const RISE_MS: u64 = 900;
pub const SCAFFOLD_MS: u64 = 1500;
pub const MAX_FLOORS: i32 = 18;

/// A deterministic scramble of a few integers, for which windows are lit.
pub fn scramble(a: u32, b: u32, c: u32) -> u32 {
    let mut x =
        a.wrapping_mul(0x9E37_79B9) ^ b.wrapping_mul(0x85EB_CA6B) ^ c.wrapping_mul(0xC2B2_AE35);
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^ (x >> 12)
}

pub fn floors(lines: u64) -> i32 {
    let mut n = 0u64;
    while (n + 1) * (n + 1) * 6 <= lines {
        n += 1;
    }
    (1 + n as i32).min(MAX_FLOORS)
}

pub fn floor_px(cam: &Camera) -> i32 {
    cam.hw * 3 / 8
}

struct Windows<'a> {
    id: u32,
    fp: i32,
    task: Option<&'a Task>,
    lit: u32,
}

impl Facade for Windows<'_> {
    fn floor_px(&self) -> i32 {
        self.fp
    }

    fn window(&self, right: bool, col: i32, floor: i32) -> Option<u32> {
        let task = self.task.filter(|t| t.tested_ms.is_some())?;
        let total = task.passed + task.failed;
        let roll = scramble(self.id, col as u32 * 2 + right as u32, floor as u32) % 1000;
        let lit = total > 0 && roll < task.passed * 1000 / total;
        Some(if lit { self.lit } else { WINDOW_DARK })
    }
}

/// The footprint of the building middle on screen.
pub fn base(cam: &Camera, city: &City, b: &Building) -> (i32, i32) {
    let (bx, by) = block_origin(city.districts[b.district].block);
    cam.centre(bx + b.tile.0, by + b.tile.1)
}

pub fn draw(f: &mut Frame, cam: &Camera, city: &City, id: usize, now: u64, lit: u32) {
    let b = &city.buildings[id];
    let (cx, cy) = base(cam, city, b);
    let age = now.saturating_sub(b.born_ms).min(RISE_MS) as i32;
    let full = floors(b.lines) * floor_px(cam).max(2);
    let h = (full * age / RISE_MS as i32).max(1);
    let p =
        Prism { cx, cy, a: cam.hw * 3 / 4, h, top: WALL_TOP, left: WALL_LEFT, right: WALL_RIGHT };
    let task = city.tasks.get(&b.task);
    prism(f, &p, &Windows { id: id as u32, fp: floor_px(cam), task, lit });
    if task.is_some_and(|t| t.tested_ms.is_some() && t.failed > 0) {
        super::damage::cracks(f, &p, id as u32);
        super::damage::smoke(f, &p, now, id as u32);
    }
    let on_it = |a: &&crate::world::Agent| a.building == Some(id) && !a.halted;
    let worked = city.agents.iter().any(|a| on_it(&a));
    if worked || now.saturating_sub(b.edited_ms) < SCAFFOLD_MS {
        scaffold(f, &p);
        for (n, a) in city.agents.iter().filter(on_it).enumerate() {
            let climb = ((now / 90) as i32 + a.id as i32 * 7 + n as i32 * 5) % p.h.max(1);
            let x = cx - p.a - 2 + n as i32 * 3;
            super::figure::figure(f, x, eave(&p, -p.a) + p.h - climb, cam.hw, agent(a.id));
        }
    }
}

fn scaffold(f: &mut Frame, p: &Prism) {
    let (x0, x1) = (p.cx - p.a - 1, p.cx + p.a);
    for x in [x0, x1] {
        let top = eave(p, x - p.cx);
        f.vspan(x, top - 2, top + p.h + 1, SCAFFOLD);
    }
    let mut y = 0;
    while y <= p.h {
        for dx in -p.a - 1..p.a + 1 {
            f.put(p.cx + dx, eave(p, dx) + y, SCAFFOLD);
        }
        y += 5;
    }
}
