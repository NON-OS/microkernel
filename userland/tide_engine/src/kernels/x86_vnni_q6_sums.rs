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
//! The sums of a Q6_K block for `x86_vnni_q6`: four rows against up to two
//! groups of sixteen packed activations. A value q (-32..=31) is met as
//! q + 32 (0..=63), an unsigned byte; each 16-value sub-block is summed
//! by vpdpbusd and multiplied by its signed scale. The 32 added is taken
//! back out as 32 times the sum over the sub-blocks of scale times the
//! the sub-block sum of the activation, eight i16 multiply-adds from the batch
//! pairs (`tiles_sums`). Every step is exact in i32.

use super::tiles::TILE_ROWS as T;
use super::x86_wide_k::load512_i8;
use core::arch::x86_64::*;

/// Rows formed at once.
const R: usize = 4;
/// A row block of values plus 32: 64 steps of four.
type Run<'a> = &'a [[u8; 4]; 64];
/// The packed block of a group: 64 steps of sixteen activations' four values.
type Packed<'a> = &'a [[i8; 64]; 64];

/// Four rows' block sums against `G` groups: `[group][row]`.
#[target_feature(enable = "avx512f,avx512bw,avx512vl,avx512vnni,avx2,f16c")]
fn four<const G: usize>(
    u: [Run; R],
    sc: [[i8; 16]; R],
    b: [Packed; G],
    pairs: [&[i8]; G],
) -> [[__m512i; R]; G] {
    let mut acc = [[_mm512_setzero_si512(); R]; G];
    let scales: [[i8; R]; 16] = core::array::from_fn(|s| core::array::from_fn(|r| sc[r][s]));
    for (s, ks) in scales.iter().enumerate() {
        let mut sub = [[_mm512_setzero_si512(); R]; G];
        for step in 4 * s..4 * s + 4 {
            let a: [__m512i; G] = core::array::from_fn(|g| load512_i8(&b[g][step]));
            for r in 0..R {
                let w = _mm512_set1_epi32(i32::from_le_bytes(u[r][step]));
                for g in 0..G {
                    sub[g][r] = _mm512_dpbusd_epi32(sub[g][r], w, a[g]);
                }
            }
        }
        for (r, k) in ks.iter().enumerate() {
            let k = _mm512_set1_epi32(*k as i32);
            for g in 0..G {
                acc[g][r] = _mm512_add_epi32(acc[g][r], _mm512_mullo_epi32(sub[g][r], k));
            }
        }
    }
    for g in 0..G {
        let p: [__m512i; 8] = core::array::from_fn(|i| load512_i8(&pairs[g][64 * i..]));
        for r in 0..R {
            let mut off = _mm512_setzero_si512();
            for (i, pi) in p.iter().enumerate() {
                let two = (sc[r][2 * i] as i16 as u16 as i32) | ((sc[r][2 * i + 1] as i32) << 16);
                off = _mm512_add_epi32(off, _mm512_madd_epi16(*pi, _mm512_set1_epi32(two)));
            }
            acc[g][r] = _mm512_sub_epi32(acc[g][r], _mm512_slli_epi32::<5>(off));
        }
    }
    acc
}

/// `c[g]`: block `b` sums of the sixteen rows (`u`, `len` values
/// apart, scales `sc`) against group g packed at `p[g]` with its pairs.
#[target_feature(enable = "avx512f,avx512bw,avx512vl,avx512vnni,avx2,f16c")]
pub(super) fn sums<const G: usize>(
    (u, sc): (&[u8], &[[i8; 16]]),
    len: usize,
    b: usize,
    (p, pairs): ([&[i8]; G], [&[i8]; G]),
    c: &mut [[i32; T * T]],
) {
    let packed: [Packed; G] =
        core::array::from_fn(|g| p[g][..64 * 64].as_chunks().0.try_into().expect("4096 bytes"));
    for first in (0..T).step_by(R) {
        let runs = core::array::from_fn(|r| {
            let from = (first + r) * len + 256 * b;
            u[from..from + 256].as_chunks().0.try_into().expect("256 values")
        });
        let scales = core::array::from_fn(|r| sc[first + r]);
        for (g, rows) in four::<G>(runs, scales, packed, pairs).iter().enumerate() {
            for (r, v) in rows.iter().enumerate() {
                let tile = &mut c[g][T * (first + r)..T * (first + r) + T];
                // SAFETY: `tile` is sixteen writable i32, as the store
                // writes, and the store has no alignment rule.
                unsafe { _mm512_storeu_si512(tile.as_mut_ptr().cast(), *v) };
            }
        }
    }
}
