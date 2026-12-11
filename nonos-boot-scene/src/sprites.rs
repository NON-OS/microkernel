// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! The motes drawn over the frame as soft discs, larger the further they
//! are from the plane in focus, added to what is under them.

use crate::beat::Staging;
use crate::math::exp;
use crate::particles::{mote, COUNT};
use crate::scene::{project, tone};

/// The distance in focus: the mark.
const FOCUS: f32 = 3.9;

pub fn draw(px: &mut [u32], stride: usize, w: u32, h: u32, st: &Staging, t: f32) {
    if st.look.halo < 0.2 {
        return;
    }
    let unit = h as f32 / 1080.0;
    for i in 0..COUNT {
        let (p, bright) = mote(i, t);
        let Some((sx, sy, z)) = project(p, w, h) else { continue };
        let blur = ((z - FOCUS).abs() * 9.0 + 2.0) * unit;
        let c = st.look.light
            * (bright * 0.05 * st.lit * (0.7 + st.look.energy) * (6.0 / (blur / unit)));
        let reach = (blur * 1.2) as i32 + 1;
        for dy in -reach..=reach {
            for dx in -reach..=reach {
                let (x, y) = (sx as i32 + dx, sy as i32 + dy);
                if x < 0 || y < 0 || x >= w as i32 || y >= h as i32 {
                    continue;
                }
                let (fx, fy) = (x as f32 + 0.5 - sx, y as f32 + 0.5 - sy);
                let q = (fx * fx + fy * fy) / (blur * blur);
                /* A disc with a soft edge and a faint bright rim, as a lens draws it. */
                let k = (1.0 - q).clamp(0.0, 1.0).min(1.0)
                    * (0.8 + 0.4 * exp(-(1.0 - q) * (1.0 - q) * 60.0));
                if k <= 0.0 {
                    continue;
                }
                let at = y as usize * stride + x as usize;
                px[at] = add(px[at], [tone(c.x * k), tone(c.y * k), tone(c.z * k)]);
            }
        }
    }
}

fn add(argb: u32, c: [u32; 3]) -> u32 {
    let ch = |s: u32, v: u32| (((argb >> s) & 0xFF) + v).min(255) << s;
    0xFF00_0000 | ch(16, c[0]) | ch(8, c[1]) | ch(0, c[2])
}
