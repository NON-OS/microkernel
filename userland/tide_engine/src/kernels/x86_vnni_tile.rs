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
//! The tile unit split K-quant sums formed by VNNI, for CPUs with AVX-512
//! VNNI and no AMX. The packed batch puts sixteen activations' four bytes
//! side by side, as one 512-bit register; the four bytes of a weight row,
//! broadcast, meet all sixteen in one vpdpbusd, each lane summing four
//! products into its own i32. The runs given are unsigned bytes (Q4_K
//! are 0..=105, `x86_amx_split`; Q6_K are made so, `x86_vnni_q6`), so
//! every product and sum is exact and each sum tile holds what
//! `Tiles::hi_lo` forms from the same runs. Four rows meet up to two
//! groups at once: each broadcast serves both groups, and the sixteen sums
//! run as independent chains in registers.

use super::tiles::TILE_ROWS as T;
use super::x86_wide_k::load512_i8;
use core::arch::x86_64::*;

/// Rows formed at once.
const R: usize = 4;

/// A row run over one block: 64 steps of four values.
type Run<'a> = &'a [[i8; 4]; 64];
/// The packed block of a group: 64 steps of sixteen activations' four values.
type Packed<'a> = &'a [[i8; 64]; 64];

/// Four rows' hi and lo sums against `G` groups: `[group][hi, lo][row]`.
#[target_feature(enable = "avx512f,avx512bw,avx512vl,avx512vnni,avx2,f16c")]
fn four<const G: usize>(h: [Run; R], l: [Run; R], b: [Packed; G]) -> [[[__m512i; R]; 2]; G] {
    let mut acc = [[[_mm512_setzero_si512(); R]; 2]; G];
    for s in 0..64 {
        let a: [__m512i; G] = core::array::from_fn(|g| load512_i8(&b[g][s]));
        for r in 0..R {
            let wh = _mm512_set1_epi32(i32::from_le_bytes(h[r][s].map(|v| v as u8)));
            let wl = _mm512_set1_epi32(i32::from_le_bytes(l[r][s].map(|v| v as u8)));
            for g in 0..G {
                acc[g][0][r] = _mm512_dpbusd_epi32(acc[g][0][r], wh, a[g]);
                acc[g][1][r] = _mm512_dpbusd_epi32(acc[g][1][r], wl, a[g]);
            }
        }
    }
    acc
}

/// One block run of a row, from `stride`-apart rows at value `at`.
fn run(v: &[i8], m: usize, stride: usize, at: usize) -> Run<'_> {
    let from = m * stride + at;
    v[from..from + 256].as_chunks().0.try_into().expect("256 values")
}

/// `c[2 g]` and `c[2 g + 1]`: the hi and lo runs' sums over values
/// `at..at + 256` of sixteen rows `stride` apart, against group g of
/// those packed at `b` (4096 bytes each). Row the sixteen sums of m, one per
/// activation, are at 16 m of each sum tile.
#[target_feature(enable = "avx512f,avx512bw,avx512vl,avx512vnni,avx2,f16c")]
pub(super) fn hi_lo<const G: usize>(
    (hi, lo): (&[i8], &[i8]),
    stride: usize,
    at: usize,
    b: [&[i8]; G],
    c: &mut [[i32; T * T]],
) {
    let packed: [Packed; G] =
        core::array::from_fn(|g| b[g][..64 * 64].as_chunks().0.try_into().expect("4096 bytes"));
    for first in (0..T).step_by(R) {
        let h = core::array::from_fn(|r| run(hi, first + r, stride, at));
        let l = core::array::from_fn(|r| run(lo, first + r, stride, at));
        let sums = four::<G>(h, l, packed);
        for (g, two) in sums.iter().enumerate() {
            for (k, rows) in two.iter().enumerate() {
                for (r, v) in rows.iter().enumerate() {
                    let tile = &mut c[2 * g + k][T * (first + r)..T * (first + r) + T];
                    // SAFETY: `tile` is sixteen writable i32, as the store
                    // writes, and the store has no alignment rule.
                    unsafe { _mm512_storeu_si512(tile.as_mut_ptr().cast(), *v) };
                }
            }
        }
    }
}
