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
//! The sums of a Q4_K block for `x86_vnni_k4`: four rows' nibbles against up
//! to two groups of sixteen packed activations, each 32-value sub-block
//! summed by vpdpbusd and then multiplied by its scale, exactly in i32.

use super::tiles::TILE_ROWS as T;
use super::x86_amx_kfold::Facts;
use super::x86_wide_k::load512_i8;
use core::arch::x86_64::*;

/// Rows formed at once.
const R: usize = 4;
/// A row block of nibbles: 64 steps of four values.
type Run<'a> = &'a [[u8; 4]; 64];
/// The packed block of a group: 64 steps of sixteen activations' four values.
type Packed<'a> = &'a [[i8; 64]; 64];

/// Four rows' scaled sums against `G` groups: `[group][row]`.
#[target_feature(enable = "avx512f,avx512bw,avx512vl,avx512vnni,avx2,f16c")]
fn four<const G: usize>(q: [Run; R], sc: [[u8; 8]; R], b: [Packed; G]) -> [[__m512i; R]; G] {
    let mut acc = [[_mm512_setzero_si512(); R]; G];
    let scales: [[u8; R]; 8] = core::array::from_fn(|s| core::array::from_fn(|r| sc[r][s]));
    for (s, ks) in scales.iter().enumerate() {
        let mut sub = [[_mm512_setzero_si512(); R]; G];
        for step in 8 * s..8 * s + 8 {
            let a: [__m512i; G] = core::array::from_fn(|g| load512_i8(&b[g][step]));
            for r in 0..R {
                let w = _mm512_set1_epi32(i32::from_le_bytes(q[r][step]));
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
    acc
}

/// `c[g]`: block `b` scaled sums of the sixteen rows (`q`, `len`
/// nibbles apart) against group g packed at `p[g]`; row m at 16 m.
#[target_feature(enable = "avx512f,avx512bw,avx512vl,avx512vnni,avx2,f16c")]
pub(super) fn sums<const G: usize>(
    q: &[u8],
    len: usize,
    facts: &[Facts],
    b: usize,
    p: [&[i8]; G],
    c: &mut [[i32; T * T]],
) {
    let packed: [Packed; G] =
        core::array::from_fn(|g| p[g][..64 * 64].as_chunks().0.try_into().expect("4096 bytes"));
    for first in (0..T).step_by(R) {
        let runs = core::array::from_fn(|r| {
            let from = (first + r) * len + 256 * b;
            q[from..from + 256].as_chunks().0.try_into().expect("256 nibbles")
        });
        let sc = core::array::from_fn(|r| facts[first + r].0 .0);
        for (g, rows) in four::<G>(runs, sc, packed).iter().enumerate() {
            for (r, v) in rows.iter().enumerate() {
                let tile = &mut c[g][T * (first + r)..T * (first + r) + T];
                // SAFETY: `tile` is sixteen writable i32, as the store
                // writes, and the store has no alignment rule.
                unsafe { _mm512_storeu_si512(tile.as_mut_ptr().cast(), *v) };
            }
        }
    }
}
