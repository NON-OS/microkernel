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
//! The Blueprint pass: the grid of the ground, the outline of each block (the five
//! landmarks in their own colour), then every building back to front as a
//! filled prism with its edges, floor lines and roof in the colour of its state,
//! the agents at work on its roof, and the kernel refusals over all.

use alloc::vec::Vec;

use super::super::building::{base, floor_px, floors, shown};
use super::super::frame::{mix, Frame};
use super::super::iso::Camera;
use super::super::palette::agent;
use super::super::scene::blocks;
use super::ink::*;
use super::state_of;
use crate::world::layout::{
    block_origin, AGORA_BLOCK, BLOCK, HALL_BLOCK, HARBOUR_BLOCK, KERNEL_BLOCK, PLANT_BLOCK, PLOTS,
};
use crate::world::City;

/// The outline colour of a landmark block; a district is that of the grid.
fn outline(block: u32) -> u32 {
    match block {
        HALL_BLOCK => AMBER,
        PLANT_BLOCK => AMBER,
        KERNEL_BLOCK => CYAN,
        HARBOUR_BLOCK => mix(INK, CYAN, 150),
        AGORA_BLOCK => MAGENTA,
        _ => RULE,
    }
}

fn ground(f: &mut Frame, cam: &Camera, blocks: u32) {
    f.rect(0, 0, f.width(), f.height(), INK);
    for b in 0..blocks {
        let (bx, by) = block_origin(b);
        // The tiles' grid inside, then the edge of the block over it.
        for t in 1..BLOCK {
            line(f, cam.corner(bx + t, by), cam.corner(bx + t, by + BLOCK), GRID, 0);
            line(f, cam.corner(bx, by + t), cam.corner(bx + BLOCK, by + t), GRID, 0);
        }
        let c = outline(b);
        for t in [0, BLOCK] {
            line(f, cam.corner(bx + t, by), cam.corner(bx + t, by + BLOCK), c, 0);
            line(f, cam.corner(bx, by + t), cam.corner(bx + BLOCK, by + t), c, 0);
        }
    }
}

/// A prism at `(cx, cy)`, `a` half wide and `h` tall, filled so what is
/// behind it is hidden, then outlined in `c`.
pub(super) fn prism(f: &mut Frame, (cx, cy, a): (i32, i32, i32), h: i32, c: u32) {
    let b = a / 2;
    for dx in -a..a {
        let half = dx.abs() / 2;
        let (roof, wall, end) = (cy - h - b + half, cy - h + b - half, cy + b - half);
        f.vspan(cx + dx, roof, wall, mix(ROOF, c, 26));
        f.vspan(cx + dx, wall, end, if dx < 0 { WALL_L } else { WALL_R });
    }
    let (l, r, n, s) = ((cx - a, cy), (cx + a, cy), (cx, cy - b), (cx, cy + b));
    let up = |p: (i32, i32)| (p.0, p.1 - h);
    for (p, q) in [(l, s), (s, r), (up(l), up(n)), (up(n), up(r)), (up(r), up(s)), (up(s), up(l))] {
        line(f, p, q, c, 70);
    }
    for p in [l, s, r] {
        line(f, p, up(p), c, 70);
    }
}

/// Faint lines across the two front faces at each floor.
fn floor_lines(f: &mut Frame, (cx, cy, a): (i32, i32, i32), shown: i32, fp: i32, c: u32) {
    let faint = mix(WALL_L, c, 80);
    let mut y = fp;
    while y < shown {
        let (l, s, r) = ((cx - a, cy - y), (cx, cy + a / 2 - y), (cx + a, cy - y));
        line(f, l, s, faint, 0);
        line(f, s, r, faint, 0);
        y += fp;
    }
}

/// Draws `city` at `now` in the Blueprint look, through the model look
/// camera `cam`.
pub fn draw(city: &City, now: u64, f: &mut Frame, cam: &Camera) {
    ground(f, cam, blocks(city));
    // Back to front, the landmarks among the buildings by the model look
    // depth: a landmark counts as the far plots of its block.
    let landmark = |b: u32| {
        let (bx, by) = block_origin(b);
        (bx + by + PLOTS, usize::MAX - b as usize)
    };
    let mut order: Vec<(i32, usize)> = (0..city.buildings.len())
        .map(|id| {
            let b = &city.buildings[id];
            let (bx, by) = block_origin(city.districts[b.district].block);
            (bx + by + b.tile.0 + b.tile.1, id)
        })
        .chain(super::landmarks::BLOCKS.into_iter().map(landmark))
        .collect();
    order.sort_unstable();
    let fp = floor_px(cam);
    for (_, id) in order {
        if id >= city.buildings.len() {
            super::landmarks::draw(f, cam, city, (usize::MAX - id) as u32);
            continue;
        }
        let b = &city.buildings[id];
        let at = base(cam, city, id);
        let h = shown(cam, b, now);
        let c = edge(state_of(city, id, now));
        prism(f, at, h, c);
        if floors(b.lines) > 1 {
            floor_lines(f, at, h, fp, c);
        }
        let on_it = city.agents.iter().filter(|g| g.building == Some(id) && !g.halted);
        for (k, g) in on_it.enumerate() {
            let (x, y) = (at.0 - at.2 / 2 + k as i32 * 3, at.1 - h - 1);
            f.rect(x - 1, y - 1, 3, 3, agent(g.id));
            line(f, (x, y + 1), (x, y + 2 + fp), mix(INK, agent(g.id), 120), 0);
        }
    }
    super::super::kernel::sparks(f, cam, city, now);
}
