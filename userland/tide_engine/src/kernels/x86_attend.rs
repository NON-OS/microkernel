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
//! eight running sums, element i into sum i mod 8, each step one fused
//! multiply-add, then the eight added pairwise. Eight keys are taken at once, one register of
//! sums each; a transpose puts key the sum j of the k in lane k of register j, and
//! the pairwise adds of the eight registers give each lane its key score
//! by the same tree. The weighing keeps 64 outputs in registers while the
//! keys go by, each output adding its keys' terms in key order, each term
//! one fused multiply-add as `fused::fma` rounds it.

use super::x86::{dot8, load_ps};
use super::x86_attend_sum::finish;
use core::arch::x86_64::*;

/// Keys `first..first + 8` of `ks` against `q`, each `dot8(q, key) *
/// scale`; the keys' length is `q.len()`, a multiple of 8.
#[target_feature(enable = "avx2,fma")]
pub(super) fn block8(q: &[f32], ks: &[f32], first: usize, scale: f32) -> [f32; 8] {
    let hd = q.len();
    let mut acc = [_mm256_setzero_ps(); 8];
    for c in (0..hd).step_by(8) {
        let x = load_ps(&q[c..]);
        for (k, a) in acc.iter_mut().enumerate() {
            let y = load_ps(&ks[(first + k) * hd + c..]);
            *a = _mm256_fmadd_ps(x, y, *a);
        }
    }
    finish(acc, scale)
}

/// `out[k]`: `dot8(q, key k) * scale` for each `q.len()`-value key in `ks`.
#[target_feature(enable = "avx2,fma")]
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
#[target_feature(enable = "avx2,fma")]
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
                *a = _mm256_fmadd_ps(pv, load_ps(&v[8 * j..]), *a);
            }
        }
        for (j, a) in acc.iter().enumerate().take(w) {
            o[d0 + 8 * j..d0 + 8 * j + 8].copy_from_slice(&super::x86::lanes(*a));
        }
    }
    for (k, pk) in p.iter().enumerate() {
        for d in whole..hv {
            o[d] = super::fused::fma(*pk, vs[k * hv + d], o[d]);
        }
    }
}
