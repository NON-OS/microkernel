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
//! Two queries of a cache head at once on AVX2, as `x86_attend_two` does
//! on AVX-512: the two share each load of a key or a value. Sixteen
//! registers hold half of what that file keeps, so a score block takes its
//! eight keys four at a time and the weighing 32 outputs at a time. Each
//! sum still adds its terms in the same order, so the score of each query and
//! output are `x86_attend::block8` and `x86_attend_many::weigh`.

use super::x86::{lanes, load_ps};
use super::x86_attend_sum::finish;
use core::arch::x86_64::*;

/// `block8` for queries `q0` and `q1` against keys `first..first + 8`.
#[target_feature(enable = "avx2,fma")]
pub(super) fn block8x2(
    q0: &[f32],
    q1: &[f32],
    ks: &[f32],
    first: usize,
    scale: f32,
) -> [[f32; 8]; 2] {
    let hd = q0.len();
    // Checked once here rather than at every load below.
    assert!(hd.is_multiple_of(8) && q1.len() == hd && ks.len() >= (first + 8) * hd);
    let (mut a0, mut a1) = ([_mm256_setzero_ps(); 8], [_mm256_setzero_ps(); 8]);
    for half in [0, 4] {
        let (mut s0, mut s1) = ([_mm256_setzero_ps(); 4], [_mm256_setzero_ps(); 4]);
        for c in (0..hd).step_by(8) {
            // SAFETY: c + 8 <= hd, so eight f32 from c are inside each query
            // (checked above); the loads have no alignment rule.
            let (x0, x1) = unsafe {
                (_mm256_loadu_ps(q0.as_ptr().add(c)), _mm256_loadu_ps(q1.as_ptr().add(c)))
            };
            for k in 0..4 {
                // SAFETY: as above, inside key `first + half + k`, in `ks`.
                let y = unsafe { _mm256_loadu_ps(ks.as_ptr().add((first + half + k) * hd + c)) };
                s0[k] = _mm256_fmadd_ps(x0, y, s0[k]);
                s1[k] = _mm256_fmadd_ps(x1, y, s1[k]);
            }
        }
        a0[half..half + 4].copy_from_slice(&s0);
        a1[half..half + 4].copy_from_slice(&s1);
    }
    [finish(a0, scale), finish(a1, scale)]
}

/// Outputs `d0..d0 + 8 w` (w at most 4) of two queries with the values of
/// `keys` weighed in, in key order.
#[target_feature(enable = "avx2,fma")]
fn weigh2(
    (p0, p1): (&[f32], &[f32]),
    vs: &[f32],
    keys: core::ops::Range<usize>,
    (hv, d0, w): (usize, usize, usize),
    (o0, o1): (&mut [f32], &mut [f32]),
) {
    let (mut a0, mut a1) = ([_mm256_setzero_ps(); 4], [_mm256_setzero_ps(); 4]);
    for j in 0..w {
        a0[j] = load_ps(&o0[d0 + 8 * j..]);
        a1[j] = load_ps(&o1[d0 + 8 * j..]);
    }
    // Checked once here rather than at every load below.
    assert!(d0 + 8 * w <= hv && vs.len() >= keys.end * hv && p0.len().min(p1.len()) >= keys.end);
    for k in keys {
        let (w0, w1) = (_mm256_set1_ps(p0[k]), _mm256_set1_ps(p1[k]));
        for j in 0..w {
            // SAFETY: d0 + 8 j + 8 <= hv, so the eight f32 are inside key
            // k value, which `vs` holds (checked above); no alignment rule.
            let x = unsafe { _mm256_loadu_ps(vs.as_ptr().add(k * hv + d0 + 8 * j)) };
            a0[j] = _mm256_fmadd_ps(w0, x, a0[j]);
            a1[j] = _mm256_fmadd_ps(w1, x, a1[j]);
        }
    }
    for j in 0..w {
        o0[d0 + 8 * j..d0 + 8 * j + 8].copy_from_slice(&lanes(a0[j]));
        o1[d0 + 8 * j..d0 + 8 * j + 8].copy_from_slice(&lanes(a1[j]));
    }
}

/// `x86_attend_many::weigh` for the leading queries that come in pairs
/// reaching the same keys, the block of values from `first`; how many.
#[target_feature(enable = "avx2,fma")]
pub(super) fn weigh_pairs(
    p: &[f32],
    vs: &[f32],
    upto: &[usize],
    (n, first): (usize, usize),
    o: &mut [f32],
) -> usize {
    let hv = o.len() / upto.len();
    let whole = hv - hv % 8;
    let mut paired = 0;
    while paired + 1 < upto.len() && upto[paired] == upto[paired + 1] {
        let keys = first..(first + super::x86_attend_many::VALUES).min(upto[paired]);
        let (a, b) = o[paired * hv..(paired + 2) * hv].split_at_mut(hv);
        let ps = (&p[paired * n..], &p[(paired + 1) * n..]);
        for d0 in (0..whole).step_by(32) {
            let w = (whole - d0).min(32) / 8;
            weigh2(ps, vs, keys.clone(), (hv, d0, w), (&mut *a, &mut *b));
        }
        for k in keys {
            for d in whole..hv {
                a[d] = super::fused::fma(ps.0[k], vs[k * hv + d], a[d]);
                b[d] = super::fused::fma(ps.1[k], vs[k * hv + d], b[d]);
            }
        }
        paired += 2;
    }
    paired
}
