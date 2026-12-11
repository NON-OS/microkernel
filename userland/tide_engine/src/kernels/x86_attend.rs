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
//! `attend::head` scores and weighing on AVX2. A score is `dot8`:
//! eight running sums, element i into sum i mod 8, multiply then add, then
//! the eight added pairwise. Eight keys are taken at once, one register of
//! sums each; a transpose puts key the sum j of the k in lane k of register j, and
//! the pairwise adds of the eight registers give each lane its key score
//! by the same tree. The weighing keeps 64 outputs in registers while the
//! keys go by, each output adding its keys' terms in key order.

use super::x86::{dot8, load_ps};
use core::arch::x86_64::*;

/// Lane k of register j: lane j of `r[k]`.
#[target_feature(enable = "avx2")]
pub(super) fn transpose(r: [__m256; 8]) -> [__m256; 8] {
    let t: [__m256; 8] = core::array::from_fn(|i| {
        let (a, b) = (r[2 * (i / 2)], r[2 * (i / 2) + 1]);
        if i % 2 == 0 {
            _mm256_unpacklo_ps(a, b)
        } else {
            _mm256_unpackhi_ps(a, b)
        }
    });
    let u: [__m256; 8] = core::array::from_fn(|i| {
        let (a, b) = (t[(i / 4) * 4 + (i % 4) / 2], t[(i / 4) * 4 + (i % 4) / 2 + 2]);
        if i % 2 == 0 {
            _mm256_shuffle_ps::<0b01_00_01_00>(a, b)
        } else {
            _mm256_shuffle_ps::<0b11_10_11_10>(a, b)
        }
    });
    core::array::from_fn(|j| {
        let (lo, hi) = (u[j % 4], u[j % 4 + 4]);
        if j < 4 {
            _mm256_permute2f128_ps::<0x20>(lo, hi)
        } else {
            _mm256_permute2f128_ps::<0x31>(lo, hi)
        }
    })
}

/// Keys `first..first + 8` of `ks` against `q`, each `dot8(q, key) *
/// scale`; the keys' length is `q.len()`, a multiple of 8.
#[target_feature(enable = "avx2")]
pub(super) fn block8(q: &[f32], ks: &[f32], first: usize, scale: f32) -> [f32; 8] {
    let hd = q.len();
    let mut acc = [_mm256_setzero_ps(); 8];
    for c in (0..hd).step_by(8) {
        let x = load_ps(&q[c..]);
        for (k, a) in acc.iter_mut().enumerate() {
            let y = load_ps(&ks[(first + k) * hd + c..]);
            *a = _mm256_add_ps(*a, _mm256_mul_ps(x, y));
        }
    }
    let l = transpose(acc);
    let sum = _mm256_add_ps(
        _mm256_add_ps(_mm256_add_ps(l[0], l[1]), _mm256_add_ps(l[2], l[3])),
        _mm256_add_ps(_mm256_add_ps(l[4], l[5]), _mm256_add_ps(l[6], l[7])),
    );
    super::x86::lanes(_mm256_mul_ps(sum, _mm256_set1_ps(scale)))
}

/// `out[k]`: `dot8(q, key k) * scale` for each `q.len()`-value key in `ks`.
#[target_feature(enable = "avx2")]
pub(super) fn scores(q: &[f32], ks: &[f32], scale: f32, out: &mut [f32]) {
    let hd = q.len();
    let whole = if hd.is_multiple_of(8) { out.len() - out.len() % 8 } else { 0 };
    for first in (0..whole).step_by(8) {
        out[first..first + 8].copy_from_slice(&block8(q, ks, first, scale));
    }
    for (k, s) in out.iter_mut().enumerate().skip(whole) {
        *s = dot8(q, &ks[k * hd..(k + 1) * hd]) * scale;
    }
}

/// `o[d] += p[k] * vs[k][d]` for every key k in order, each `o.len()`
/// values long.
#[target_feature(enable = "avx2")]
pub(super) fn weigh(p: &[f32], vs: &[f32], o: &mut [f32]) {
    let hv = o.len();
    let whole = hv - hv % 8;
    for d0 in (0..whole).step_by(64) {
        let w = (whole - d0).min(64) / 8;
        let mut acc: [__m256; 8] = core::array::from_fn(|j| {
            if j < w {
                load_ps(&o[d0 + 8 * j..])
            } else {
                _mm256_setzero_ps()
            }
        });
        for (k, pk) in p.iter().enumerate() {
            let pv = _mm256_set1_ps(*pk);
            let v = &vs[k * hv + d0..];
            for (j, a) in acc.iter_mut().enumerate().take(w) {
                *a = _mm256_add_ps(*a, _mm256_mul_ps(pv, load_ps(&v[8 * j..])));
            }
        }
        for (j, a) in acc.iter().enumerate().take(w) {
            o[d0 + 8 * j..d0 + 8 * j + 8].copy_from_slice(&super::x86::lanes(*a));
        }
    }
    for (k, pk) in p.iter().enumerate() {
        for d in whole..hv {
            o[d] += pk * vs[k * hv + d];
        }
    }
}
