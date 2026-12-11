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
//! Sixteen Q4_K rows against a packed batch on AVX-512 VNNI, scaled after
//! summing. The values of a row are nibbles (0..=15), unsigned bytes as they
//! are, so vpdpbusd sums a 32-value sub-block of a row against sixteen
//! activations at once, exactly; one multiply by the sub-block 6-bit
//! scale then adds it to the sum of the block. That is half the products the
//! hi and lo runs of the tile unit take (`x86_amx_split`), and the same
//! integers: the sum stands as the lo tile beside a zero hi tile, so the
//! AMX kernel fold (8 hi + lo) and store give the bits of every other class.

use super::batch::ActRow;
use super::tiles::TILE_ROWS as T;
use super::x86_amx_kfold::{fold_block, Facts};
use super::x86_amx_rows::{store, Acc};
use super::x86_wide_k::load512_i8;
use crate::quant::q4_k;
use alloc::vec;
use alloc::vec::Vec;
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
    for s in 0..8 {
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
        for r in 0..R {
            let k = _mm512_set1_epi32(sc[r][s] as i32);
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
fn sums<const G: usize>(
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

#[target_feature(enable = "avx512f,avx512bw,avx512vl,avx512vnni,avx2,f16c")]
pub(super) fn q4_k(w: &[u8], row_bytes: usize, acts: &[ActRow], packed: &[i8], out: &mut [f32]) {
    let blocks = row_bytes / q4_k::BLOCK;
    let len = 256 * blocks;
    let mut q = vec![0u8; T * len];
    let mut facts: Vec<Facts> = Vec::with_capacity(T * blocks);
    for b in 0..blocks {
        for m in 0..T {
            let blk = &w[m * row_bytes + q4_k::BLOCK * b..][..q4_k::BLOCK];
            super::x86_split_block::nibbles(blk, &mut q[m * len + 256 * b..]);
            facts.push((q4_k::scales_mins(&blk[4..16]), q4_k::multipliers(blk)));
        }
    }
    let zero = [0i32; T * T];
    let mut c = [[0i32; T * T]; 2];
    for (k, pair) in acts.chunks(2 * T).enumerate() {
        let groups: Vec<&[ActRow]> = pair.chunks(T).collect();
        let mut acc: [Acc; 2] = [[_mm512_setzero_ps(); T]; 2];
        for b in 0..blocks {
            let rows = &facts[T * b..T * (b + 1)];
            let p = |g: usize| &packed[T * ((2 * k + g) * len + 256 * b)..];
            if groups.len() == 2 {
                sums::<2>(&q, len, rows, b, [p(0), p(1)], &mut c);
            } else {
                sums::<1>(&q, len, rows, b, [p(0)], &mut c);
            }
            for (j, group) in groups.iter().enumerate() {
                fold_block(&mut acc[j], &zero, &c[j], rows, group, b);
            }
        }
        for (j, group) in groups.iter().enumerate() {
            store(&acc[j], 2 * k + j, group.len(), acts.len(), out);
        }
    }
}
