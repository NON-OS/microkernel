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

//! The official NØNOS logo, the mark beside its wordmark, from the brand
//! kit's file (assets/logo-132.nxm), in one flat colour at any height.

use nonos_app_skeleton::PaintBuffer;

use super::pixels::{dim, mix};

static LOGO: &[u8] = include_bytes!("../assets/logo-132.nxm");

/// How wide the logo is `h` pixels high.
pub fn logo_w(h: u32) -> u32 {
    match (dim(LOGO, 4), dim(LOGO, 6)) {
        (Some(w), Some(full)) if full != 0 => (w * h + full / 2) / full,
        _ => 0,
    }
}

/// Draw the logo `h` pixels high with its top left at (x, y). Each pixel
/// takes the mean coverage of the part of the picture it stands for.
pub fn logo(fb: &mut PaintBuffer, x: u32, y: u32, h: u32, argb: u32) {
    let (Some(sw), Some(sh)) = (dim(LOGO, 4), dim(LOGO, 6)) else { return };
    let w = logo_w(h);
    if w == 0 || h == 0 {
        return;
    }
    for dy in 0..h.min(fb.height.saturating_sub(y)) {
        let rows = span(dy, h, sh);
        for dx in 0..w.min(fb.width.saturating_sub(x)) {
            let a = mean(sw, span(dx, w, sw), rows);
            let i = (y + dy) as usize * fb.stride_words as usize + (x + dx) as usize;
            if let Some(p) = fb.pixels.get_mut(i).filter(|_| a != 0) {
                *p = mix(*p, argb, a);
            }
        }
    }
}

/// The part of `from` pixels that pixel `at` of `to` covers, in 256ths.
fn span(at: u32, to: u32, from: u32) -> (u32, u32) {
    let edge = |n: u32| (u64::from(n) * u64::from(from) * 256 / u64::from(to)) as u32;
    (edge(at), edge(at + 1).max(edge(at) + 1))
}

fn mean(sw: u32, (x0, x1): (u32, u32), (y0, y1): (u32, u32)) -> u32 {
    let (mut sum, mut area) = (0u64, 0u64);
    for y in y0 / 256..y1.div_ceil(256) {
        let high = overlap(y, y0, y1);
        for x in x0 / 256..x1.div_ceil(256) {
            let part = high * overlap(x, x0, x1);
            let a = LOGO.get(8 + (y * sw + x) as usize).copied().unwrap_or(0);
            sum += part * u64::from(a);
            area += part;
        }
    }
    (sum / area.max(1)) as u32
}

fn overlap(cell: u32, from: u32, to: u32) -> u64 {
    u64::from((cell * 256 + 256).min(to).saturating_sub((cell * 256).max(from)))
}
