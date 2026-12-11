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
//! The harbour: two timber piers, a gantry crane and a lighthouse, and a
//! ship for each recent build. A sealed container rides a build with a
//! signed receipt, glowing; a plain one a build without; an ember one a
//! build that failed. A new ship sails in along the channel to its berth.

use super::boxes::block_box;
use super::facade::Blank;
use super::frame::{mix, Frame};
use super::iso::Camera;
use super::light::{face, LEFT, RIGHT, ROOF};
use super::palette::*;
use super::prism::{prism, Prism};
use super::shapes::drum;
use crate::world::layout::{block_origin, HARBOUR_BLOCK, PLOTS};
use crate::world::{City, Ship};

pub const SAIL_MS: u64 = 1200;
/// Berths: three along each pier.
pub const BERTHS: usize = 6;
const TIMBER: u32 = 0xFF6A_5444;
const PIERS: [i32; 2] = [1, 4];

fn boxed(f: &mut Frame, cx: i32, cy: i32, a: i32, h: i32, c: u32) {
    prism(
        f,
        &Prism { cx, cy, a, h, top: face(c, ROOF), left: face(c, LEFT), right: face(c, RIGHT) },
        &Blank,
    );
}

pub fn draw(f: &mut Frame, cam: &Camera, city: &City, now: u64) {
    let hw = cam.hw;
    for ty in PIERS {
        for tx in 0..PLOTS - 1 {
            block_box(f, cam, HARBOUR_BLOCK, (tx, ty), hw, (hw / 6).max(1), TIMBER);
        }
    }
    crane(f, cam);
    let shown = city.ships.len().min(BERTHS);
    let recent = &city.ships[city.ships.len() - shown..];
    for (berth, ship) in recent.iter().enumerate().rev() {
        let (row, slot) = (berth / 3, (berth % 3) as i32);
        let (bx, by) = block_origin(HARBOUR_BLOCK);
        let (x, y) = cam.centre(bx + 1 + slot * 2, by + PIERS[row] + 1);
        let left = SAIL_MS.saturating_sub(now.saturating_sub(ship.t_ms)) as i32;
        let back = left * 4 / SAIL_MS as i32;
        hull(f, cam, x - back * hw, y - back * hw / 2, ship);
    }
    lighthouse(f, cam);
}

/// A hull of three sections, stern to bow along the channel, and its cargo.
fn hull(f: &mut Frame, cam: &Camera, x: i32, y: i32, ship: &Ship) {
    let hw = cam.hw;
    let (sx, sy) = (hw / 2, hw / 4);
    let cargo = match (ship.ok, ship.sealed) {
        (false, _) => EMBER,
        (true, true) => SEALED,
        (true, false) => 0xFF8C_8678,
    };
    for k in -1..=1 {
        let a = if k == 1 { hw / 4 + 1 } else { hw / 3 + 1 };
        boxed(f, x + k * sx, y + k * sy, a, hw / 4 + 1, HULL);
    }
    let deck = y - hw / 4 - 1;
    boxed(f, x - sx, deck - sy, hw / 5 + 1, hw / 3, 0xFFE0_DCD4);
    for k in 0..2 {
        let (cx, cy) = (x + k * sx / 2, deck + k * sy / 2);
        boxed(f, cx, cy, hw / 4 + 1, hw / 4 + 1, mix(cargo, 0xFF00_0000, k as u32 * 40));
    }
    if ship.sealed && ship.ok {
        f.glow(x, deck - hw / 4, hw / 2, SEALED, 140, 200);
    }
}

fn crane(f: &mut Frame, cam: &Camera) {
    let hw = cam.hw;
    let (bx, by) = block_origin(HARBOUR_BLOCK);
    let (x, y) = cam.centre(bx + PLOTS - 1, by);
    let tall = hw * 4;
    let steel = 0xFFD0_8A2A;
    for dx in [-hw / 2, hw / 2] {
        f.rect(x + dx, y - tall, 2, tall, steel);
    }
    let rung = (hw / 2).max(2);
    let mut up = rung;
    while up < tall {
        for s in 0..hw {
            f.put(x - hw / 2 + s, y - up + s / 2 - hw / 4, steel);
        }
        up += rung;
    }
    for s in -hw..hw * 2 {
        f.rect(x + s, y - tall + s / 4, 1, 2, 0xFFE0_9A36);
    }
    f.glow(x + hw * 2, y - tall + hw / 2, (hw / 4).max(2), KERNEL, 200, 256);
}

fn lighthouse(f: &mut Frame, cam: &Camera) {
    let hw = cam.hw;
    let (bx, by) = block_origin(HARBOUR_BLOCK);
    let (x, y) = cam.centre(bx + PLOTS - 1, by + PLOTS - 1);
    let band = (hw / 2).max(1);
    for k in 0..6 {
        let c = if k % 2 == 0 { 0xFFE8_E4DC } else { 0xFFC0_3A30 };
        drum(f, x, y - k * band, hw / 3 + 1, band, face(c, LEFT), face(c, ROOF));
    }
    f.glow(x, y - 6 * band - band / 2, hw * 2, 0xFFFF_F0C0, 90, 256);
    f.glow(x, y - 6 * band - band / 2, hw / 3 + 1, 0xFFFF_F8E0, 255, 256);
}
