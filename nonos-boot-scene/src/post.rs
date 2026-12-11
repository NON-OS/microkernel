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

//! The lens and the air, after the frame is lit: bloom around everything
//! bright, a long anamorphic streak off the brightest light, and rays of
//! the backlight streaming through the counters of the mark. All on a
//! quarter size copy, blurred and added back, in linear light.

use alloc::vec;
use alloc::vec::Vec;

use crate::math::{v3, V3};
use crate::rays::rays;

/// Factor the post passes work at, below the frame.
const Q: usize = 4;

/// The bright part of `hdr` at a quarter of its size.
fn bright(hdr: &[V3], w: usize, h: usize, cut: f32) -> (Vec<V3>, usize, usize) {
    let (bw, bh) = (w / Q, h / Q);
    let mut out = vec![v3(0.0, 0.0, 0.0); bw * bh];
    for y in 0..bh {
        for x in 0..bw {
            let mut s = v3(0.0, 0.0, 0.0);
            for dy in 0..Q {
                let row = (y * Q + dy) * w + x * Q;
                for c in &hdr[row..row + Q] {
                    s = s + v3((c.x - cut).max(0.0), (c.y - cut).max(0.0), (c.z - cut).max(0.0));
                }
            }
            out[y * bw + x] = s * (1.0 / (Q * Q) as f32);
        }
    }
    (out, bw, bh)
}

/// A box blur of radius `r` along x (or along y), three times over: close
/// to a gaussian.
fn blur(buf: &mut [V3], w: usize, h: usize, r: usize, along_x: bool) {
    let (n, lines) = if along_x { (w, h) } else { (h, w) };
    let at = |line: usize, i: usize| if along_x { line * w + i } else { i * w + line };
    let mut tmp = vec![v3(0.0, 0.0, 0.0); n];
    for _ in 0..3 {
        for line in 0..lines {
            let mut acc = v3(0.0, 0.0, 0.0);
            for i in 0..=r.min(n - 1) {
                acc = acc + buf[at(line, i)];
            }
            for i in 0..n {
                tmp[i] = acc * (1.0 / (2 * r + 1) as f32);
                if i + r + 1 < n {
                    acc = acc + buf[at(line, i + r + 1)];
                }
                if i >= r {
                    acc = acc - buf[at(line, i - r)];
                }
            }
            for i in 0..n {
                buf[at(line, i)] = tmp[i];
            }
        }
    }
}

/// `buf` read between its pixels, for a frame pixel (x, y).
fn smooth(buf: &[V3], w: usize, h: usize, x: usize, y: usize) -> V3 {
    let fx = ((x as f32 + 0.5) / Q as f32 - 0.5).clamp(0.0, (w - 1) as f32);
    let fy = ((y as f32 + 0.5) / Q as f32 - 0.5).clamp(0.0, (h - 1) as f32);
    let (x0, y0) = (fx as usize, fy as usize);
    let (x1, y1) = ((x0 + 1).min(w - 1), (y0 + 1).min(h - 1));
    let (tx, ty) = (fx - x0 as f32, fy - y0 as f32);
    let top = buf[y0 * w + x0] * (1.0 - tx) + buf[y0 * w + x1] * tx;
    let bot = buf[y1 * w + x0] * (1.0 - tx) + buf[y1 * w + x1] * tx;
    top * (1.0 - ty) + bot * ty
}

/// Add the passes to `hdr`. `shine` is the backlight seen past the mark,
/// the source of the rays; the rays leave from (cx, cy) in frame pixels.
pub fn finish(hdr: &mut [V3], shine: &[V3], w: usize, h: usize, cx: f32, cy: f32, energy: f32) {
    let (mut glow, bw, bh) = bright(hdr, w, h, 0.35);
    let mut streak = glow.clone();
    blur(&mut glow, bw, bh, 6, true);
    blur(&mut glow, bw, bh, 6, false);
    blur(&mut streak, bw, bh, 40, true);
    let (src, _, _) = bright(shine, w, h, 0.0);
    let beams = rays(&src, bw, bh, cx / Q as f32, cy / Q as f32);
    /* One quarter size buffer of everything the passes add, then one read
    between its samples per pixel. */
    let mut add = glow;
    for (i, a) in add.iter_mut().enumerate() {
        *a = *a * (0.45 + 0.6 * energy) + streak[i] * 0.25 + beams[i] * (1.6 + 1.6 * energy);
    }
    for y in 0..h {
        for x in 0..w {
            hdr[y * w + x] = hdr[y * w + x] + smooth(&add, bw, bh, x, y);
        }
    }
}

/// The darkening toward the corners a lens gives.
pub fn vignette(x: f32, y: f32, w: u32, h: u32) -> f32 {
    let (dx, dy) = ((x / w as f32 - 0.5) * 1.6, y / h as f32 - 0.5);
    1.0 - 0.55 * (dx * dx + dy * dy)
}
