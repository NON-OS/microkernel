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

//! The mark lit from its tile in integers: per frame a handful of tables
//! (the studio by reflected direction, the sweep band, the glow), per pixel
//! only lookups, multiplies and adds. Light is in 4096ths: 4096 is 1.0.

use alloc::vec;
use alloc::vec::Vec;

use crate::look::Look;
use crate::math::exp;
use crate::tile::{unoct, Tile, ACROSS, AO, COVER, FRES, GLOW, HALO, INLAY, KEY, RX, RY};

pub const ONE: u32 = 4096;
const ENV: usize = 64;

/// What does not change between frames: the studio, by reflected direction
/// on a 64 by 64 octahedral grid, as its white and its cyan parts.
pub struct Studio {
    env: Vec<(u16, u16)>,
}

impl Studio {
    pub fn new() -> Studio {
        let mut env = Vec::with_capacity(ENV * ENV);
        for a in 0..ENV {
            for b in 0..ENV {
                let r = unoct((a * 4 + 2) as u8, (b * 4 + 2) as u8);
                let (white, back) = crate::light::studio_parts(r);
                env.push(((white * ONE as f32) as u16, (back * ONE as f32) as u16));
            }
        }
        Studio { env }
    }
}

impl Default for Studio {
    fn default() -> Self {
        Self::new()
    }
}

/// The lit mark at tile size: linear light per channel, already weighted
/// by how much of each pixel the mark covers, with its glow added.
pub struct Lit {
    pub rgb: Vec<[u32; 3]>,
}

fn fx(v: f32) -> u32 {
    (v.max(0.0) * ONE as f32) as u32
}

/// Light `tile` under `look`, its lights up to `lit` (0 to 1).
pub fn relight(tile: &Tile, studio: &Studio, look: &Look, lit: f32, out: &mut Lit) {
    let n = (tile.size * tile.size) as usize;
    if out.rgb.len() != n {
        out.rgb = vec![[0; 3]; n];
    }
    let c = [look.light.x, look.light.y, look.light.z];
    let body = [look.body.x, look.body.y, look.body.z];
    let lit_k = fx(lit);
    let back_k: [u32; 3] = core::array::from_fn(|i| fx(c[i] * (0.6 + 1.2 * look.energy)));
    let inlay_k: [u32; 3] = core::array::from_fn(|i| fx(c[i] * (0.9 + 2.2 * look.energy)));
    let body0: [u32; 3] = core::array::from_fn(|i| fx(body[i] * 0.15));
    let body1: [u32; 3] = core::array::from_fn(|i| fx(body[i] * 0.85));
    let glow_k: [u32; 3] = core::array::from_fn(|i| fx(c[i] * look.halo * 0.012));
    let halo_k: [u32; 3] = core::array::from_fn(|i| fx(c[i] * (0.05 + 0.12 * look.energy)));
    /* The sweep band and the glow, by their stored byte. */
    let band: [u32; 256] = core::array::from_fn(|a| match look.sweep {
        Some(at) => {
            let b = ((a as f32 / 255.0) * 4.0 - 2.0 - at) / 0.16;
            fx(exp(-b * b) * 1.4)
        }
        None => 0,
    });
    let glow: [u32; 256] = core::array::from_fn(|g| fx((g as f32 / (256.0 - g as f32)).min(8.0)));
    let p = |k: usize| tile.plane(k);
    let (rx, ry, fres, cover, ao, key, inlay, across, gl) =
        (p(RX), p(RY), p(FRES), p(COVER), p(AO), p(KEY), p(INLAY), p(ACROSS), p(GLOW));
    let halo = p(HALO);
    for i in 0..n {
        /* A corner of the tile the mark, its glow and its bloom leave
        dark: nothing to light. */
        if cover[i] == 0 && gl[i] == 0 && halo[i] == 0 {
            out.rgb[i] = [0; 3];
            continue;
        }
        let g = glow[gl[i] as usize];
        let mut rgb = [0u32; 3];
        if cover[i] > 0 {
            let (w, b) = studio.env[(rx[i] as usize >> 2) * ENV + (ry[i] as usize >> 2)];
            let f = fres[i] as u32 * ao[i] as u32 / 255;
            let sweep = band[across[i] as usize] * f.max(31) / 255;
            for ch in 0..3 {
                let d = (body0[ch] + body1[ch] * key[i] as u32 / 255) * ao[i] as u32 / 255;
                let white = if ch == 2 { w as u32 * 1065 / 1024 } else { w as u32 };
                let s = (white + ((b as u32 * back_k[ch]) >> 12)) * f / 255;
                let mark = d + s + (inlay_k[ch] * inlay[i] as u32 / 255) + sweep;
                rgb[ch] = mark * cover[i] as u32 / 255;
            }
        }
        for ch in 0..3 {
            let bloom = halo_k[ch] * halo[i] as u32 / 255;
            rgb[ch] = ((rgb[ch] + ((g * glow_k[ch]) >> 12) + bloom) * lit_k) >> 12;
        }
        out.rgb[i] = rgb;
    }
}
