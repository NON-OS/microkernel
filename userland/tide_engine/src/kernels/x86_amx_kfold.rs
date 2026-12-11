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
    // Each minimum covers two groups of 16: their sums in pairs,
    // the -= half of `fold::q4_k_step`, lane by lane.
    let pairs: [__m512i; 8] = core::array::from_fn(|j| {
        let v: [i32; T] = core::array::from_fn(|n| {
            group
                .get(n)
                .map_or(0, |a| a.bsums[16 * b + 2 * j] as i32 + a.bsums[16 * b + 2 * j + 1] as i32)
        });
        // SAFETY: sixteen readable i32; no alignment rule.
        unsafe { _mm512_loadu_si512(v.as_ptr().cast()) }
    });
    let da = per_act(group, |a| a.d[b]);
    for (m, row) in acc.iter_mut().enumerate() {
        let ((_, mn), (dw, mw)) = rows[m];
        let mut imin = _mm512_setzero_si512();
        for (j, pair) in pairs.iter().enumerate() {
            imin =
                _mm512_add_epi32(imin, _mm512_mullo_epi32(*pair, _mm512_set1_epi32(mn[j] as i32)));
        }
        let taken = _mm512_mul_ps(_mm512_cvtepi32_ps(imin), _mm512_mul_ps(_mm512_set1_ps(mw), da));
        // SAFETY: the sixteen i32 lie of row m at 16 m in each sum tile.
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
