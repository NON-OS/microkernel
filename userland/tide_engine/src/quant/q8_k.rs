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
//! Q8_K: the activation format K-quant weights take. 256 signed bytes with
//! an f32 scale, and the sums of each 16 for the weights' minimums.

pub const QK: usize = 256;

/// ggml nearest_int: round half to even.
fn nearest(v: f32) -> i32 {
    libm::rintf(v) as i32
}

/// Quantizes `x` as the reference of ggml does: the scale comes from the value
/// of largest magnitude, the first one found, with its sign.
pub fn quantize(x: &[f32], d: &mut [f32], qs: &mut [i8], bsums: &mut [i16]) {
    let blocks = x.chunks_exact(QK).zip(qs.chunks_exact_mut(QK)).zip(bsums.chunks_exact_mut(16));
    for (((xb, qb), sb), db) in blocks.zip(d.iter_mut()) {
        let (mut amax, mut max) = (0f32, 0f32);
        for v in xb {
            if libm::fabsf(*v) > amax {
                amax = libm::fabsf(*v);
                max = *v;
            }
        }
        if amax == 0.0 {
            *db = 0.0;
            qb.fill(0);
            sb.fill(0);
            continue;
        }
        let iscale = -127.0 / max;
        for (q, v) in qb.iter_mut().zip(xb) {
            *q = nearest(iscale * v).min(127) as i8;
        }
        for (s, g) in sb.iter_mut().zip(qb.chunks_exact(16)) {
            *s = g.iter().map(|q| *q as i16).sum();
        }
        *db = 1.0 / iscale;
    }
}
