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

//! The street lights are the network: each burns with the traffic in its
//! way (in or out) and pools its light on the catwalk under it, and is a
//! dim, unlit panel while that way is quiet.

use crate::canvas::Pen;
use crate::colour::add;
use crate::props::put;
use crate::street::LAMPS_AT;
use crate::{Renderer, WINDOWS};

/// The lights' glow.
const GLOW: [u8; 3] = [70, 190, 230];
/// The pool's half width and depth on the catwalk, in pixels.
const POOL: (i64, i64) = (30, 7);

impl Renderer {
    pub(crate) fn draw_lamps(&mut self, cam: i64, g: i64) {
        for (at, look, way) in LAMPS_AT {
            let on = self.level[WINDOWS + way].clamp(0.0, 1.0);
            let pen = Pen { frame: look, flip: false, bright: 70 + (186.0 * on) as u16 };
            let lamp = &self.art.lamp;
            put(&mut self.canvas, lamp, at, lamp.h as i64, pen, cam, g);
            if on <= 0.0 {
                continue;
            }
            let (cx, c) = (at as i64 - cam, &mut self.canvas);
            for dy in -POOL.1..=POOL.1 {
                for dx in -POOL.0..=POOL.0 {
                    let (fx, fy) = (dx as f32 / POOL.0 as f32, dy as f32 / POOL.1 as f32);
                    let d = fx * fx + fy * fy;
                    let (x, y) = (cx + dx, g - 4 + dy);
                    if d >= 1.0 || x < 0 || y < 0 || x >= c.w as i64 || y >= c.h as i64 {
                        continue;
                    }
                    let i = y as usize * c.w + x as usize;
                    c.px[i] = add(c.px[i], GLOW, (on * (1.0 - d) * 120.0) as u16);
                }
            }
        }
    }
}
