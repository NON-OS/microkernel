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
//! The Q4_K block of one group folded from its split sums (`x86_amx_split`):
//! the scaled sum of each row, 8 times the hi tile plus those of the lo tile, and the
//! minimums taken away, as `fold::q4_k_step` does, lane by lane.

use super::batch::ActRow;
use super::tiles::TILE_ROWS as T;
use super::x86_amx_rows::{per_act, plus, Acc};
use core::arch::x86_64::*;

/// The row facts `x86_amx_k` reads once a task: the scales of each row and
/// minimums, and its two multipliers.
pub(super) type Facts = (([u8; 8], [u8; 8]), (f32, f32));

/// Adds block `b` of `group` into `acc`, from its hi and lo sum tiles.
#[target_feature(enable = "avx512f,avx512bw,avx512vl")]
pub(super) fn fold_block(
    acc: &mut Acc,
    hi: &[i32; 256],
    lo: &[i32; 256],
    rows: &[Facts],
    group: &[ActRow],
    b: usize,
) {
    // Each minimum covers two groups of 16: their sums in pairs, two
    // minimums' pairs a lane, as i16 (a pair of sums is at most 16 * 2 * 127
    // in magnitude, a minimum at most 63), so one i16 multiply-add takes two
    // minimums at once, exactly: the -= half of `fold::q4_k_step`.
    let quads: [__m512i; 4] = core::array::from_fn(|q| {
        let v: [i32; T] = core::array::from_fn(|n| {
            group.get(n).map_or(0, |a| {
                let s =
                    |j: usize| a.bsums[16 * b + 2 * j] as i32 + a.bsums[16 * b + 2 * j + 1] as i32;
                (s(2 * q) & 0xffff) | (s(2 * q + 1) << 16)
            })
        });
        // SAFETY: `v` is an array of sixteen i32, as the 512-bit load
        // reads, and the load has no alignment rule.
        unsafe { _mm512_loadu_si512(v.as_ptr().cast()) }
    });
    let da = per_act(group, |a| a.d[b]);
    for (m, row) in acc.iter_mut().enumerate() {
        let ((_, mn), (dw, mw)) = rows[m];
        let mut imin = _mm512_setzero_si512();
        for (q, quad) in quads.iter().enumerate() {
            let m2 = mn[2 * q] as i32 | (mn[2 * q + 1] as i32) << 16;
            imin = _mm512_add_epi32(imin, _mm512_madd_epi16(*quad, _mm512_set1_epi32(m2)));
        }
        let taken = _mm512_mul_ps(_mm512_cvtepi32_ps(imin), _mm512_mul_ps(_mm512_set1_ps(mw), da));
        // SAFETY: m < 16 and each sum tile is 256 i32, so the sixteen
        // from 16 m are inside it; the loads have no alignment rule.
        let (h, l) = unsafe {
            (
                _mm512_loadu_si512(hi[T * m..].as_ptr().cast()),
                _mm512_loadu_si512(lo[T * m..].as_ptr().cast()),
            )
        };
        let isum = _mm512_add_epi32(_mm512_slli_epi32::<3>(h), l);
        *row = _mm512_sub_ps(plus(*row, isum, dw, da), taken);
    }
}
