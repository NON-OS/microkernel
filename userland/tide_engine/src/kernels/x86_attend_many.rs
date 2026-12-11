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
//! Many queries of one cache head at once (`attend::heads`) on AVX2: each
//! block of keys, and each block of values, is met by every query that
//! reaches it while it is in cache, instead of every query reading every
//! key. Each score is `x86_attend::block8` or `dot8`, and each output
//! adds its keys' terms in key order, so the bits are `attend::head`.

use super::x86::{dot8, lanes, load_ps};
use super::x86_attend::block8;
use super::{x86_attend_pair, x86_attend_two};
use core::arch::x86_64::*;

/// Values a block of the weighing takes.
pub(super) const VALUES: usize = 16;

/// `s[i * n + k]`: query i score against key k, for k below `upto[i]`;
/// the queries are `hd` values each in `qs`. Two queries that both reach a
/// whole block take it together: in `x86_attend_two` with `wide` (a class
/// with AVX-512), else in `x86_attend_pair`.
#[target_feature(enable = "avx2,fma")]
pub(super) fn scores(
    qs: &[f32],
    ks: &[f32],
    upto: &[usize],
    scale: f32,
    n: usize,
    s: &mut [f32],
    wide: bool,
) {
    let hd = qs.len() / upto.len();
    let whole = |i: usize, first: usize| first + 8 <= upto[i] && hd.is_multiple_of(8);
    for first in (0..n).step_by(8) {
        let mut i = 0;
        while i < upto.len() {
            let q = |i: usize| &qs[i * hd..(i + 1) * hd];
            if i + 1 < upto.len() && whole(i, first) && whole(i + 1, first) {
                let two = if wide {
                    // SAFETY: `wide` is set only for the classes with
                    // AVX-512, whose tables are handed out once CPUID shows it.
                    unsafe { x86_attend_two::block8x2(q(i), q(i + 1), ks, first, scale) }
                } else {
                    x86_attend_pair::block8x2(q(i), q(i + 1), ks, first, scale)
                };
                for (j, t) in two.iter().enumerate() {
                    s[(i + j) * n + first..(i + j) * n + first + 8].copy_from_slice(t);
                }
                i += 2;
                continue;
            }
            let row = &mut s[i * n..i * n + upto[i]];
            if whole(i, first) {
                row[first..first + 8].copy_from_slice(&block8(q(i), ks, first, scale));
            } else {
                for k in first..(first + 8).min(upto[i]) {
                    row[k] = dot8(q(i), &ks[k * hd..(k + 1) * hd]) * scale;
                }
            }
            i += 1;
        }
    }
}

/// `o[i * hv + d] += p[i * n + k] * vs[k * hv + d]` for each query i and
/// each key k below `upto[i]`, in key order.
#[target_feature(enable = "avx2,fma")]
pub(super) fn weigh(p: &[f32], vs: &[f32], upto: &[usize], n: usize, o: &mut [f32], wide: bool) {
    let hv = o.len() / upto.len();
    let whole = hv - hv % 8;
    for first in (0..n).step_by(VALUES) {
        let paired = if wide {
            // SAFETY: `wide` is set only for the classes with AVX-512, whose
            // tables are handed out once CPUID shows it.
            unsafe { x86_attend_two::weigh_pairs(p, vs, upto, (n, first), o) }
        } else {
            x86_attend_pair::weigh_pairs(p, vs, upto, (n, first), o)
        };
        for (i, u) in upto.iter().enumerate().skip(paired) {
            let keys = first..(first + VALUES).min(*u);
            let (pi, oi) = (&p[i * n..], &mut o[i * hv..(i + 1) * hv]);
            for d0 in (0..whole).step_by(64) {
                let w = (whole - d0).min(64) / 8;
                let mut acc: [__m256; 8] = core::array::from_fn(|j| {
                    if j < w {
                        load_ps(&oi[d0 + 8 * j..])
                    } else {
                        _mm256_setzero_ps()
                    }
                });
                for k in keys.clone() {
                    let (pv, v) = (_mm256_set1_ps(pi[k]), &vs[k * hv + d0..]);
                    for (j, a) in acc.iter_mut().enumerate().take(w) {
                        *a = _mm256_fmadd_ps(pv, load_ps(&v[8 * j..]), *a);
                    }
                }
                for (j, a) in acc.iter().enumerate().take(w) {
                    oi[d0 + 8 * j..d0 + 8 * j + 8].copy_from_slice(&lanes(*a));
                }
            }
            for k in keys {
                for d in whole..hv {
                    oi[d] = super::fused::fma(pi[k], vs[k * hv + d], oi[d]);
                }
            }
        }
    }
}
