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
//! The box blur of the bloom layer (city_neon box_blur.rs), each window sum
//! carried from the last, is the blur that sums each window whole, to the
//! bit: at every radius the neon look uses and one it does not, on layers
//! narrower and shorter than the window, one pixel, and the 1080p ones.

use city_neon::bloom::Layer;

/// The window summed whole along rows then columns, cut at the edges and
/// divided by 2r + 1.
fn summed(l: &Layer, r: usize) -> Vec<[u32; 3]> {
    let (w, h, n) = (l.w, l.h, (2 * r + 1) as u32);
    let mut tmp = vec![[0u32; 3]; w * h];
    for y in 0..h {
        for x in 0..w {
            let mut s = [0u32; 3];
            for k in x.saturating_sub(r)..(x + r + 1).min(w) {
                (0..3).for_each(|c| s[c] += l.px[y * w + k][c]);
            }
            tmp[y * w + x] = s.map(|v| v / n);
        }
    }
    let mut out = vec![[0u32; 3]; w * h];
    for x in 0..w {
        for y in 0..h {
            let mut s = [0u32; 3];
            for k in y.saturating_sub(r)..(y + r + 1).min(h) {
                (0..3).for_each(|c| s[c] += tmp[k * w + x][c]);
            }
            out[y * w + x] = s.map(|v| v / n);
        }
    }
    out
}

#[test]
fn the_carried_blur_is_the_summed_one() {
    let mut seed = 0x0bad_5eed_u32;
    let sizes = [(1, 1), (2, 1), (1, 3), (3, 2), (7, 5), (17, 9), (480, 244), (240, 122)];
    for (w, h) in sizes {
        for r in [1, 2, 3, 4] {
            let px = (0..w * h)
                .map(|_| {
                    seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                    [seed >> 24, (seed >> 16) & 0xFF, (seed >> 8) & 0xFF]
                })
                .collect();
            let mut l = Layer { w, h, px };
            let want = summed(&l, r);
            l.blur(r);
            assert!(l.px == want, "{w}x{h} at radius {r}");
        }
    }
}
