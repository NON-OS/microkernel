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

/// ggml nearest_int for what `quantize` rounds: round half to even.
/// Adding 1.5 * 2^23 leaves no bits below the unit for any |v| under 2^22,
/// so the add rounds as rint does (to nearest, ties to even) and the
/// subtraction is exact: the rintf of libm, without its call. `quantize` never
/// rounds a finite value that large: each value is at most the block
/// largest magnitude, which the scale takes to 127. An infinite or NaN
/// value comes through the add and subtraction unchanged, and saturates
/// or zeroes in the conversion as the result of rintf does.
#[inline(always)]
fn nearest(v: f32) -> i32 {
    const SHIFT: f32 = 12_582_912.0;
    ((v + SHIFT) - SHIFT) as i32
}

#[cfg(test)]
mod tests {
    #[test]
    fn nearest_is_rintf() {
        let mut s = 7u64;
        for k in 0..2_000_000u32 {
            s = crate::sample::splitmix64(s);
            let v = match k % 4 {
                0 if f32::from_bits(s as u32).abs() >= 4_194_304.0 => f32::INFINITY,
                0 => f32::from_bits(s as u32),
                1 => (s as i32 as f32) / 65_536.0,
                2 => (k as f32 - 1_000_000.0) / 2.0,
                _ => ((s >> 40) as f32 - 8_388_608.0) * 0.5,
            };
            assert_eq!(super::nearest(v), libm::rintf(v) as i32, "{v} ({:#x})", v.to_bits());
        }
    }
}

/// Quantizes `x` as the reference of ggml does: the scale comes from the value
/// of largest magnitude, the first one found, with its sign.
pub fn quantize(x: &[f32], d: &mut [f32], qs: &mut [i8], bsums: &mut [i16]) {
    let blocks = x.chunks_exact(QK).zip(qs.chunks_exact_mut(QK)).zip(bsums.chunks_exact_mut(16));
    for (((xb, qb), sb), db) in blocks.zip(d.iter_mut()) {
        // The largest magnitude, NaN passed over, then the first value
        // that has it: the one a scan keeping each strictly larger finds.
        let amax = xb.iter().fold(0f32, |m, v| m.max(libm::fabsf(*v)));
        if amax == 0.0 {
            *db = 0.0;
            qb.fill(0);
            sb.fill(0);
            continue;
        }
        let max = *xb.iter().find(|v| libm::fabsf(**v) == amax).unwrap_or(&amax);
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
