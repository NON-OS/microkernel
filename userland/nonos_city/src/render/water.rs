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
//! The water of the harbour: deep in the middle, lighter where it meets the
//! quay, with the light of the moon lying on it in still streaks.

use super::building::scramble;
use super::frame::{mix, Frame};
use super::iso::Camera;
use super::palette::{WATER, WATER_DEEP, WATER_GLINT};
use super::prism::diamond;
use crate::world::layout::PLOTS;

pub fn water(f: &mut Frame, cam: &Camera, bx: i32, by: i32) {
    let mid = PLOTS / 2;
    for ty in 0..PLOTS {
        for tx in 0..PLOTS {
            let from_mid = (tx - mid).abs().max((ty - mid).abs());
            let c = mix(WATER_DEEP, WATER, (from_mid * 256 / mid.max(1)) as u32);
            let (x, y) = cam.centre(bx + tx, by + ty);
            diamond(f, x, y, cam.hw, c);
        }
    }
    let streaks = PLOTS * 3;
    for n in 0..streaks {
        let tx = (scramble(n as u32, bx as u32, 41) % PLOTS as u32) as i32;
        let ty = (scramble(n as u32, by as u32, 43) % PLOTS as u32) as i32;
        let (x, y) = cam.centre(bx + tx, by + ty);
        let len = cam.hw / 3 + (scramble(n as u32, 5, 47) % (cam.hw.max(1) as u32 / 2 + 1)) as i32;
        let alpha = 60 + scramble(n as u32, 9, 53) % 90;
        for s in 0..len {
            f.add_px(
                x - len / 2 + s,
                y,
                WATER_GLINT,
                alpha * (len - (2 * s - len).abs()) as u32 / len as u32,
            );
        }
    }
}
