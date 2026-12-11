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
//! `x86_attend_two` weighing sixteen outputs a register: each output is
//! its own sum of its keys' terms in key order, one fused multiply-add a
//! key, so a 512-bit register of sixteen gives the bits eight lanes give.

use core::arch::x86_64::*;

/// Outputs `d0..d0 + 16 w` (w at most 8) of two queries (`o0`, `o1`,
/// weights `p0`, `p1`) with the values of `keys` weighed in, in key order.
#[target_feature(enable = "avx512f,avx512vl,avx2,fma")]
pub(super) fn weigh2(
    (p0, p1): (&[f32], &[f32]),
    vs: &[f32],
    keys: core::ops::Range<usize>,
    (hv, d0, w): (usize, usize, usize),
    (o0, o1): (&mut [f32], &mut [f32]),
) {
    // Checked once here rather than at every access below.
    assert!(w <= 8 && d0 + 16 * w <= hv && o0.len().min(o1.len()) >= hv);
    assert!(vs.len() >= keys.end * hv && p0.len().min(p1.len()) >= keys.end);
    let (mut a0, mut a1) = ([_mm512_setzero_ps(); 8], [_mm512_setzero_ps(); 8]);
    for j in 0..w {
        // SAFETY: d0 + 16 j + 16 <= hv <= the length of each output (checked
        // above); the loads have no alignment rule.
        unsafe {
            a0[j] = _mm512_loadu_ps(o0.as_ptr().add(d0 + 16 * j));
            a1[j] = _mm512_loadu_ps(o1.as_ptr().add(d0 + 16 * j));
        }
    }
    for k in keys {
        let (w0, w1) = (_mm512_set1_ps(p0[k]), _mm512_set1_ps(p1[k]));
        for j in 0..w {
            // SAFETY: d0 + 16 j + 16 <= hv, so the sixteen f32 are inside
            // the value of key k, which `vs` holds (checked above).
            let x = unsafe { _mm512_loadu_ps(vs.as_ptr().add(k * hv + d0 + 16 * j)) };
            a0[j] = _mm512_fmadd_ps(w0, x, a0[j]);
            a1[j] = _mm512_fmadd_ps(w1, x, a1[j]);
        }
    }
    for j in 0..w {
        // SAFETY: as the loads above, inside each output; no alignment rule.
        unsafe {
            _mm512_storeu_ps(o0.as_mut_ptr().add(d0 + 16 * j), a0[j]);
            _mm512_storeu_ps(o1.as_mut_ptr().add(d0 + 16 * j), a1[j]);
        }
    }
}
