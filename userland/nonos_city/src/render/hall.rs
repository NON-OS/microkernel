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
//! The town hall, where the owner decides: a colonnaded hall on a stepped
//! podium under a dome. Its grounds are hall_grounds.rs.

use super::facade::{Blank, Facade, Pane};
use super::frame::{mix, Frame};
use super::iso::Camera;
use super::light::{face, LEFT, RIGHT, ROOF};
use super::palette::*;
use super::prism::{prism, Prism};
use super::shadow::cast;
use super::shapes::{dome, drum};
use crate::world::layout::{block_origin, HALL_BLOCK};
use crate::world::City;

/// Columns and the shadowed recesses between them, the full height.
struct Colonnade(i32);

impl Facade for Colonnade {
    fn floor_px(&self) -> i32 {
        self.0
    }

    fn window(&self, right: bool, _: i32, _: i32) -> Option<Pane> {
        let deep = if right { 0xFF2A_2630 } else { 0xFF3C_3644 };
        Some(Pane { c: deep, lit: false })
    }
}

fn centre(cam: &Camera) -> (i32, i32) {
    let (bx, by) = block_origin(HALL_BLOCK);
    cam.centre(bx + 3, by + 3)
}

pub fn shadows(f: &mut Frame, cam: &Camera) {
    let (cx, cy) = centre(cam);
    cast(f, cx, cy, cam.hw * 5 / 2, cam.hw * 3);
}

pub fn draw(f: &mut Frame, cam: &Camera, city: &City, now: u64) {
    let hw = cam.hw;
    let (cx, cy) = centre(cam);
    let step = (hw / 4).max(1);
    let stone = mix(HALL, 0xFF60_5850, 90);
    for (k, a) in [(0, hw * 5 / 2), (1, hw * 9 / 4)] {
        let p = Prism {
            cx,
            cy: cy - k * step,
            a,
            h: step,
            top: face(stone, ROOF),
            left: face(stone, LEFT),
            right: face(stone, RIGHT),
        };
        prism(f, &p, &Blank);
    }
    let floor = cy - 2 * step;
    let body_h = hw * 3 / 2;
    let body = Prism {
        cx,
        cy: floor,
        a: hw * 2,
        h: body_h,
        top: face(HALL, ROOF),
        left: face(HALL, LEFT),
        right: face(HALL, RIGHT),
    };
    prism(f, &body, &Colonnade(body_h));
    let cornice = Prism {
        cx,
        cy: floor - body_h,
        a: hw * 17 / 8,
        h: step,
        top: face(HALL, ROOF),
        left: face(HALL, 230),
        right: face(HALL, 170),
    };
    prism(f, &cornice, &Blank);
    let roof = floor - body_h - step - hw / 2;
    drum(f, cx, roof, hw, hw / 2, face(HALL, LEFT), face(HALL, ROOF));
    dome(f, cx, roof - hw / 2, hw, mix(0xFF6A_8C9A, SEALED, 40));
    let top = roof - hw / 2 - hw * 7 / 8;
    f.vspan(cx, top - hw / 2, top + 1, GOLD);
    f.glow(cx, top - hw / 2, (hw / 4).max(2), GOLD, 200, 256);
    super::hall_grounds::obelisks(f, cam, city);
    super::hall_grounds::vault(f, cam, city);
    super::hall_grounds::waiting(f, cam, city, now);
}
