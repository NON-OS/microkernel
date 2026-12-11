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
//! Bloom (art bible, section 3): only what gives off light blooms. The
//! emissive buffer is halved and blurred twice for a tight halo, halved
//! again and blurred twice for a wide one; both are read back smoothly
//! between their pixels. The wide one is also the light that neon throws
//! on the surfaces near it.

use alloc::vec::Vec;

/// A picture at a fraction of the frame, channel sums kept apart.
pub struct Layer {
    pub w: usize,
    pub h: usize,
    pub px: Vec<[u32; 3]>,
}

fn split(c: u32) -> [u32; 3] {
    [(c >> 16) & 0xFF, (c >> 8) & 0xFF, c & 0xFF]
}

fn join(c: [u32; 3]) -> u32 {
    (c[0].min(255) << 16) | (c[1].min(255) << 8) | c[2].min(255)
}

impl Layer {
    /// `src` (`w` by `h`) halved, each pixel the mean of its four.
    pub fn half(src: &[[u32; 3]], w: usize, h: usize) -> Layer {
        let (hw, hh) = ((w / 2).max(1), (h / 2).max(1));
        let mut px = alloc::vec![[0u32; 3]; hw * hh];
        for y in 0..hh {
            for x in 0..hw {
                let mut s = [0u32; 3];
                for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                    let p = src[((2 * y + dy).min(h - 1)) * w + (2 * x + dx).min(w - 1)];
                    (0..3).for_each(|k| s[k] += p[k]);
                }
                px[y * hw + x] = s.map(|v| v / 4);
            }
        }
        Layer { w: hw, h: hh, px }
    }

    pub fn from_emit(emit: &[u32], w: usize, h: usize) -> Layer {
        let full: Vec<[u32; 3]> = emit.iter().map(|&c| split(c)).collect();
        Layer::half(&full, w, h)
    }

    /// A box blur `r` wide each way, along rows then columns.
    pub fn blur(&mut self, r: usize) {
        let (w, h) = (self.w, self.h);
        let n = (2 * r + 1) as u32;
        let mut tmp = alloc::vec![[0u32; 3]; w * h];
        for y in 0..h {
            for x in 0..w {
                let mut s = [0u32; 3];
                for k in x.saturating_sub(r)..(x + r + 1).min(w) {
                    (0..3).for_each(|c| s[c] += self.px[y * w + k][c]);
                }
                tmp[y * w + x] = s.map(|v| v / n);
            }
        }
        for x in 0..w {
            for y in 0..h {
                let mut s = [0u32; 3];
                for k in y.saturating_sub(r)..(y + r + 1).min(h) {
                    (0..3).for_each(|c| s[c] += tmp[k * w + x][c]);
                }
                self.px[y * w + x] = s.map(|v| v / n);
            }
        }
    }

    /// The layer read at frame pixel (x, y) of a frame `scale` times its
    /// size, blended between its four nearest pixels.
    pub fn at(&self, x: usize, y: usize, scale: usize) -> u32 {
        let (fx, fy) = ((x * 16 / scale).saturating_sub(8), (y * 16 / scale).saturating_sub(8));
        let (x0, y0, ax, ay) = (fx / 16, fy / 16, (fx % 16) as u32, (fy % 16) as u32);
        let (x1, y1) = ((x0 + 1).min(self.w - 1), (y0 + 1).min(self.h - 1));
        let (x0, y0) = (x0.min(self.w - 1), y0.min(self.h - 1));
        let p = |x: usize, y: usize| self.px[y * self.w + x];
        let mut out = [0u32; 3];
        for (k, o) in out.iter_mut().enumerate() {
            let top = p(x0, y0)[k] * (16 - ax) + p(x1, y0)[k] * ax;
            let bot = p(x0, y1)[k] * (16 - ax) + p(x1, y1)[k] * ax;
            *o = (top * (16 - ay) + bot * ay) / 256;
        }
        join(out)
    }
}

impl Layer {
    /// Row `y` of a frame `scale` times the size of the layer, `w` pixels wide,
    /// read as `at` reads each pixel, into `out`: the vertical blend of the row is
    /// worked once instead of once a pixel.
    pub fn row(&self, y: usize, scale: usize, w: usize, out: &mut alloc::vec::Vec<u32>) {
        out.clear();
        let fy = (y * 16 / scale).saturating_sub(8);
        let (y0, ay) = ((fy / 16).min(self.h - 1), (fy % 16) as u32);
        let y1 = (fy / 16 + 1).min(self.h - 1);
        let (r0, r1) = (&self.px[y0 * self.w..][..self.w], &self.px[y1 * self.w..][..self.w]);
        let col: alloc::vec::Vec<[u32; 3]> = (0..self.w)
            .map(|x| core::array::from_fn(|k| r0[x][k] * (16 - ay) + r1[x][k] * ay))
            .collect();
        for x in 0..w {
            let fx = (x * 16 / scale).saturating_sub(8);
            let (x0, ax) = ((fx / 16).min(self.w - 1), (fx % 16) as u32);
            let x1 = (fx / 16 + 1).min(self.w - 1);
            let c: [u32; 3] =
                core::array::from_fn(|k| (col[x0][k] * (16 - ax) + col[x1][k] * ax) / 256);
            out.push(join(c));
        }
    }
}

/// The two halos of the frame.
pub struct Bloom {
    pub tight: Layer,
    pub wide: Layer,
}

pub fn bloom(emit: &[u32], w: usize, h: usize) -> Bloom {
    let mut tight = Layer::from_emit(emit, w, h);
    tight.blur(2);
    tight.blur(2);
    let mut wide = Layer::half(&tight.px, tight.w, tight.h);
    wide.blur(3);
    wide.blur(3);
    Bloom { tight, wide }
}
