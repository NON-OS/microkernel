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
//! The town hall, where the owner decides: the hall itself, a sealed pillar
//! for each approved suite and an ember one for each refused, the treasury
//! as a stack as tall as what was earned, and idle agents waiting outside.

use super::figure::figure;
use super::frame::{shade, Frame};
use super::iso::Camera;
use super::palette::*;
use super::prism::{prism, Blank, Prism};
use crate::world::layout::{block_origin, HALL_BLOCK};
use crate::world::City;

pub const PILLARS: u32 = 6;

/// A plain box at a plot of a landmark block.
pub fn block_box(
    f: &mut Frame,
    cam: &Camera,
    block: u32,
    plot: (i32, i32),
    a: i32,
    h: i32,
    c: u32,
) {
    let (bx, by) = block_origin(block);
    let (cx, cy) = cam.centre(bx + plot.0, by + plot.1);
    let p = Prism { cx, cy, a, h, top: c, left: shade(c, 190), right: shade(c, 140) };
    prism(f, &p, &Blank);
}

/// Bits needed to write `v`: the height of the treasury grows by doublings.
fn bits(v: u128) -> i32 {
    (128 - v.leading_zeros()) as i32
}

pub fn draw(f: &mut Frame, cam: &Camera, city: &City, now: u64) {
    let hw = cam.hw;
    let h = &city.hall;
    for i in 0..h.approvals.min(PILLARS) {
        block_box(f, cam, HALL_BLOCK, (1, i as i32), hw / 3, hw, SEALED);
    }
    for i in 0..h.rejections.min(PILLARS) {
        block_box(f, cam, HALL_BLOCK, (i as i32, 1), hw / 3, hw, EMBER);
    }
    block_box(f, cam, HALL_BLOCK, (3, 3), hw * 2, hw * 2, HALL);
    for (k, step) in [(0, 0), (1, hw / 3), (2, hw * 2 / 3)] {
        let (bx, by) = block_origin(HALL_BLOCK);
        let (cx, cy) = cam.centre(bx + 3, by + 3);
        let a = hw - k * hw / 4;
        let p = Prism {
            cx,
            cy: cy - hw * 2 - step,
            a,
            h: hw / 3,
            top: HALL,
            left: shade(HALL, 210),
            right: shade(HALL, 170),
        };
        prism(f, &p, &Blank);
    }
    let held = bits(h.earned.saturating_sub(h.spent)) * hw / 16;
    if held > 0 {
        block_box(f, cam, HALL_BLOCK, (5, 5), hw / 2, held, PLANT_GLOW);
    }
    if h.escrowed > 0 {
        block_box(f, cam, HALL_BLOCK, (5, 4), hw / 2, bits(h.escrowed) * hw / 16, SEALED);
    }
    let idle = city.agents.iter().filter(|a| a.building.is_none() || a.halted);
    for (n, a) in idle.enumerate() {
        let (bx, by) = block_origin(HALL_BLOCK);
        let (x, y) = cam.centre(bx + (n as i32 % 6) + 1, by + 6);
        let sway = ((now / 400 + n as u64) % 3) as i32 - 1;
        let c = if a.halted { shade(agent(a.id), 110) } else { agent(a.id) };
        figure(f, x + sway, y, hw, c);
    }
}
