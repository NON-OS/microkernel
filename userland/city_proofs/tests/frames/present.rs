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
//! The neon picture presented onto the screen (city_neon present.rs) is the
//! picture scaled k times, pixel for pixel, at any offset, clipped at the
//! the edges of screen, as the plain per-pixel scale draws it.

use city_neon::Neon;

/// The plain scale: each screen pixel the picture pixel under it.
fn reference(
    n: &Neon,
    px: &mut [u32],
    stride: usize,
    (w, h): (usize, usize),
    (ox, oy): (usize, usize),
    k: usize,
) {
    for y in oy..(oy + n.g.h * k).min(h) {
        for x in ox..(ox + n.g.w * k).min(w) {
            px[y * stride + x] = n.out[(y - oy) / k * n.g.w + (x - ox) / k];
        }
    }
}

#[test]
fn present_is_the_picture_scaled_pixel_for_pixel() {
    for (pw, ph, k, (w, h), off) in [
        (5, 3, 2, (10, 6), (0, 0)),
        (5, 3, 4, (23, 13), (1, 0)),
        (7, 4, 3, (20, 11), (0, 1)),
        (4, 4, 2, (7, 7), (0, 0)),
        (3, 2, 1, (3, 2), (0, 0)),
        (3, 2, 5, (14, 9), (0, 0)),
    ] {
        let mut n = Neon::new();
        n.g.w = pw;
        n.g.h = ph;
        n.out = (0..(pw * ph) as u32).map(|i| 0xFF00_0000 | (i * 977)).collect();
        let (mut got, mut want) = (vec![7u32; w * h], vec![7u32; w * h]);
        n.present(&mut got, w, (w, h), off, k);
        reference(&n, &mut want, w, (w, h), off, k);
        assert_eq!(got, want, "{pw}x{ph} at {k}x onto {w}x{h} at {off:?}");
    }
}
