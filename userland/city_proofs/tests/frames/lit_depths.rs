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

//! A frame whose nearest or farthest depth moves with one pixel (a tower
//! put up far off, or one taken down) is fogged against the new range
//! everywhere: the kept light is not reused for a pixel that did not change
//! itself (city_neon relight_step.rs), and the frame equals one lit afresh.

use city_neon::gbuf::{kind, Gbuf};
use city_neon::relight::Relight;

/// A wall of lit and dark windows, each pixel at its own depth.
fn wall(w: usize, h: usize) -> Gbuf {
    let mut g = Gbuf::new(w, h);
    for i in 0..w * h {
        let (x, y) = ((i % w) as i32, (i / w) as i32);
        g.albedo[i] = 0xFF20_4060 + (x as u32 % 7) * 0x0001_0101;
        g.emit[i] = if (x / 3 + y / 2) % 5 == 0 { 0xFFFF_C060 } else { 0 };
        g.depth[i] = 400 + x * 3 + y * 5;
        g.kind[i] = kind::LEFT;
    }
    g
}

fn lit_afresh(g: &Gbuf) -> Vec<u32> {
    let mut out = vec![0; g.w * g.h];
    Relight::default().light(g, false, &mut out);
    out
}

#[test]
fn one_pixel_that_moves_the_depth_range_relights_the_whole_frame() {
    let (w, h) = (96, 54);
    for far in [false, true] {
        let mut g = wall(w, h);
        let (mut kept, mut out) = (Relight::default(), vec![0; w * h]);
        kept.light(&g, false, &mut out);
        assert_eq!(out, lit_afresh(&g), "the first frame");
        // One pixel past the far end, or nearer than the near one.
        g.depth[w * h / 2] = if far { 40_000 } else { -40_000 };
        kept.light(&g, false, &mut out);
        assert_eq!(out, lit_afresh(&g), "far {far}: every pixel against the new range");
    }
}
