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
//! The grounds of the town hall: a lit obelisk for each sealed suite the owner
//! approved, an ember one for each refused and a gold one for each awaiting
//! the owner, the vault of the treasury as
//! tall as what is held, and idle agents waiting on the steps.

use super::boxes::block_box;
use super::facade::Blank;
use super::figure::figure;
use super::frame::{mix, Frame};
use super::iso::Camera;
use super::light::{face, LEFT, RIGHT, ROOF};
use super::palette::*;
use super::prism::{prism, Prism};
use crate::world::layout::{block_origin, HALL_BLOCK};
use crate::world::City;

pub const PILLARS: u32 = 5;

pub fn obelisks(f: &mut Frame, cam: &Camera, city: &City) {
    let hw = cam.hw;
    let waiting = city.hall.pending.len() as u32;
    for (count, row, c) in
        [(city.hall.approvals, 0, SEALED), (city.hall.rejections, 6, EMBER), (waiting, 2, GOLD)]
    {
        for i in 0..count.min(PILLARS) as i32 {
            let p = block_box(
                f,
                cam,
                HALL_BLOCK,
                (1 + i, row),
                hw / 5 + 1,
                hw * 3 / 2,
                mix(HALL, c, 60),
            );
            f.glow(p.cx, p.cy - p.h, hw / 2, c, 200, 256);
        }
    }
}

/// The vault: a gold-roofed strongroom as tall as the bits of what is held,
/// glowing green while anything is in escrow.
pub fn vault(f: &mut Frame, cam: &Camera, city: &City) {
    let h = &city.hall;
    let held = h.earned.saturating_sub(h.spent);
    if held == 0 && h.escrowed == 0 {
        return;
    }
    let tall = (128 - held.leading_zeros()) as i32 * cam.hw / 12 + cam.hw / 3;
    let p = block_box(f, cam, HALL_BLOCK, (6, 3), cam.hw * 2 / 3, tall, 0xFF6A_6058);
    let lid = Prism {
        cx: p.cx,
        cy: p.cy - p.h,
        a: p.a,
        h: 2,
        top: face(GOLD, ROOF),
        left: face(GOLD, LEFT),
        right: face(GOLD, RIGHT),
    };
    prism(f, &lid, &Blank);
    if h.escrowed > 0 {
        f.glow(p.cx, p.cy - p.h / 2, cam.hw, SEALED, 90, 200);
    }
}

pub fn waiting(f: &mut Frame, cam: &Camera, city: &City, now: u64) {
    let (bx, by) = block_origin(HALL_BLOCK);
    let idle = city.agents.iter().filter(|a| a.building.is_none() || a.halted);
    for (n, a) in idle.enumerate() {
        let (x, y) = cam.centre(bx + 1 + (n as i32 % 5), by + 5 + (n as i32 / 5) % 2);
        let sway = ((now / 400 + n as u64) % 3) as i32 - 1;
        let c = if a.halted { mix(agent(a.id), 0xFF00_0000, 140) } else { agent(a.id) };
        figure(f, x + sway + (n as i32 / 10) * 3, y, cam.hw, c);
    }
}
