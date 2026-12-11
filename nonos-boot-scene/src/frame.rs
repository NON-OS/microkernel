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

//! One frame from what was baked: the mark lit as the beat asks, over the
//! cipher field and the backlight, the glow it gathered, then the lens
//! passes, vignette, grain and the motes. Nothing here marches a ray.

use alloc::vec;

use crate::atlas::Atlas;
use crate::bake::Baked;
use crate::beat::{stage, Moment};
use crate::cipher::{field, Field, Memo};
use crate::light::light;
use crate::math::{mix, v3, V3};
use crate::post::{finish, vignette};
use crate::scene::{cam, Tone, EYE, FOCAL};

/// The half size buffer `b` read between its samples at frame pixel (x, y).
fn between(b: &[V3], w: usize, h: usize, x: usize, y: usize) -> V3 {
    let fx = ((x as f32 + 0.5) * 0.5 - 0.5).clamp(0.0, (w - 1) as f32);
    let fy = ((y as f32 + 0.5) * 0.5 - 0.5).clamp(0.0, (h - 1) as f32);
    let (x0, y0) = (fx as usize, fy as usize);
    let (x1, y1) = ((x0 + 1).min(w - 1), (y0 + 1).min(h - 1));
    let (tx, ty) = (fx - x0 as f32, fy - y0 as f32);
    let top = b[y0 * w + x0] * (1.0 - tx) + b[y0 * w + x1] * tx;
    let bot = b[y1 * w + x0] * (1.0 - tx) + b[y1 * w + x1] * tx;
    top * (1.0 - ty) + bot * ty
}

/// Draw moment `m` into the ARGB frame `px`, rows `stride` apart, from the
/// mark baked for the frame size.
pub fn frame(baked: &Baked, atlas: &Atlas, px: &mut [u32], stride: usize, m: &Moment<'_>) {
    let st = stage(m);
    let (w, h) = (baked.w, baked.h);
    let (wu, hu) = (w as usize, h as usize);
    /* The opening: the mark rises from below into place. */
    let rise = ((1.0 - st.pose.assembled) * 0.35 * FOCAL / 3.9 * h as f32 * 0.5) as i32;
    let f = Field {
        look: &st.look,
        eye: EYE,
        t: st.t,
        reveal: st.reveal,
        data: st.data,
        px_angle: 2.0 / h as f32 / FOCAL,
        atlas,
    };
    let (cam, tone) = (cam(), Tone::new());
    /* The cipher field at half size: it is soft and behind, and the mark
    in front keeps the whole resolution. */
    let (cw, ch) = (wu.div_ceil(2), hu.div_ceil(2));
    let mut half = vec![v3(0.0, 0.0, 0.0); cw * ch];
    for hy in 0..ch {
        let mut memo = [Memo::EMPTY; 2];
        for hx in 0..cw {
            let (fx, fy) = (hx as f32 * 2.0 + 1.0, hy as f32 * 2.0 + 1.0);
            half[hy * cw + hx] = field(&f, cam.dir(fx, fy, w, h), &mut memo);
        }
    }
    let mut hdr = vec![v3(0.0, 0.0, 0.0); wu * hu];
    let mut shine = vec![v3(0.0, 0.0, 0.0); wu * hu];
    for y in 0..h {
        let sy = y as i32 - rise;
        for x in 0..w {
            let back = st.look.light * (baked.back[y as usize * wu + x as usize] * st.look.halo);
            let code = between(&half, cw, ch, x as usize, y as usize);
            let behind = back + code;
            let (mark, cover, glow) = if sy >= 0 && (sy as u32) < h {
                let i = sy as usize * wu + x as usize;
                (baked.surf[i].map(|s| light(&s, &st.look)), baked.cover[i], baked.glow[i])
            } else {
                (None, 0.0, 0.0)
            };
            let lit: V3 = mark.unwrap_or(behind);
            let c = v3(
                mix(behind.x, lit.x, cover),
                mix(behind.y, lit.y, cover),
                mix(behind.z, lit.z, cover),
            );
            let i = y as usize * wu + x as usize;
            hdr[i] = (c + st.look.light * (glow * st.look.halo * 0.012)) * st.lit;
            shine[i] = (back + code * 0.6) * ((1.0 - cover) * st.lit);
        }
    }
    finish(&mut hdr, &shine, wu, hu, w as f32 * 0.5, h as f32 * 0.47, st.look.energy);
    for y in 0..h {
        for x in 0..w {
            let c = hdr[y as usize * wu + x as usize] * vignette(x as f32, y as f32, w, h);
            let g = (crate::particles::hash(x ^ (y << 16), m.t_ms / 33) - 0.5) * 0.0016;
            px[y as usize * stride + x as usize] =
                0xFF00_0000 | tone.of(c.x + g) << 16 | tone.of(c.y + g) << 8 | tone.of(c.z + g);
        }
    }
    crate::sprites::draw(px, stride, w, h, &st, m.t_ms as f32 / 1000.0);
}
