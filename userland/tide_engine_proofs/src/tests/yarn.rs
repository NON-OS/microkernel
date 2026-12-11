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
//! YaRN angles and scales as ggml computes them, written out here from
//! its definition: DeepSeek-V2-Lite stretch of 40 over a context of
//! 4096, 64 turned dimensions of a 192-wide head, and only those turn.

use tide_engine::forward::Turn;
use tide_engine::model::{RopeStyle, Yarn};

/// the rope_yarn of ggml for pair `i` of `dims` at position `pos`.
fn reference(pos: usize, i: usize, dims: usize, base: f32, y: &Yarn) -> (f32, f32) {
    let step = libm::powf(base, -2.0 / dims as f32);
    let extrap = (0..i).fold(pos as f32, |t, _| t * step);
    let interp = y.freq_scale * extrap;
    let ramp = 1.0 - ((i as f32 - y.corr[0]) / (y.corr[1] - y.corr[0]).max(0.001)).clamp(0.0, 1.0);
    let theta = interp * (1.0 - ramp) + extrap * ramp;
    (libm::cosf(theta) * y.mscale, libm::sinf(theta) * y.mscale)
}

#[test]
fn stretched_angles() {
    let (base, dims, head) = (10_000f32, 64usize, 192usize);
    // The correction dims for beta 32 and 1 over 4096 positions.
    let corr = |beta: f32| {
        dims as f32 * libm::logf(4096.0 / (beta * 2.0 * core::f32::consts::PI))
            / (2.0 * libm::logf(base))
    };
    let y = Yarn {
        freq_scale: 1.0 / 40.0,
        corr: [libm::floorf(corr(32.0)), libm::ceilf(corr(1.0))],
        mscale: 1.0,
        attn_scale: 0.0,
    };
    assert_eq!(y.corr, [10.0, 23.0]);
    let x: Vec<f32> = (0..2 * head).map(|i| (i as f32 * 0.37).sin()).collect();
    for pos in [0usize, 1, 7, 4095, 9000] {
        let mut got = x.clone();
        Turn { base, style: RopeStyle::Normal, factors: None, yarn: Some(y) }
            .apply(&mut got, head, dims, pos);
        for h in 0..2 {
            let (g, o) = (&got[h * head..(h + 1) * head], &x[h * head..(h + 1) * head]);
            for i in 0..dims / 2 {
                let (cos, sin) = reference(pos, i, dims, base, &y);
                let want =
                    (o[2 * i] * cos - o[2 * i + 1] * sin, o[2 * i] * sin + o[2 * i + 1] * cos);
                assert_eq!((g[2 * i], g[2 * i + 1]), want, "pos {pos} head {h} pair {i}");
            }
            assert_eq!(&g[dims..], &o[dims..], "dimensions past the turned ones stay");
        }
    }
}
