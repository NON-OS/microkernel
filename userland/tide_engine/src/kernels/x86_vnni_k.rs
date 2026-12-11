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
//! Sixteen Q4_K rows against a packed batch on AVX-512 VNNI: the AMX
//! kernel split sums (`x86_vnni_tile`), then its fold and store, so each
//! output has the bits of every other class. Q6_K is `x86_vnni_q6`; Q8_0
//! goes row by row.

use super::batch::{ActRow, BatchKind};
use super::tiles::TILE_ROWS as T;
use super::x86_amx_kfold::{fold_block, Facts};
use super::x86_amx_rows::{store, Acc};
use super::x86_amx_split::split;
use super::x86_vnni_tile::hi_lo;
use crate::quant::q4_k;
use alloc::vec::Vec;
use core::arch::x86_64::*;

#[target_feature(enable = "avx512f,avx512bw,avx512vl,avx512vnni,avx2,f16c")]
fn q4_k(w: &[u8], row_bytes: usize, acts: &[ActRow], packed: &[i8], out: &mut [f32]) {
    let blocks = row_bytes / q4_k::BLOCK;
    let len = 256 * blocks;
    let (hi, lo) = split(w, row_bytes);
    let facts: Vec<Facts> = (0..blocks)
        .flat_map(|b| (0..T).map(move |m| (m, b)))
        .map(|(m, b)| {
            let blk = &w[m * row_bytes + q4_k::BLOCK * b..][..q4_k::BLOCK];
            (q4_k::scales_mins(&blk[4..16]), q4_k::multipliers(blk))
        })
        .collect();
    let mut c = [[0i32; T * T]; 4];
    for (k, pair) in acts.chunks(2 * T).enumerate() {
        let groups: Vec<&[ActRow]> = pair.chunks(T).collect();
        let mut acc: [Acc; 2] = [[_mm512_setzero_ps(); T]; 2];
        for b in 0..blocks {
            let at = 256 * b;
            let p = |g: usize| &packed[T * ((2 * k + g) * len + at)..];
            if groups.len() == 2 {
                hi_lo::<2>((&hi, &lo), len, at, [p(0), p(1)], &mut c);
            } else {
                hi_lo::<1>((&hi, &lo), len, at, [p(0)], &mut c);
            }
            for (j, group) in groups.iter().enumerate() {
                let rows = &facts[T * b..T * (b + 1)];
                fold_block(&mut acc[j], &c[2 * j], &c[2 * j + 1], rows, group, b);
            }
        }
        for (j, group) in groups.iter().enumerate() {
            store(&acc[j], 2 * k + j, group.len(), acts.len(), out);
        }
    }
}

/// The sixteen rows of the VNNI table: `Kernels::rows16` checked the lengths.
pub(super) fn rows16(
    kind: BatchKind,
    w: &[u8],
    row_bytes: usize,
    acts: &[ActRow],
    packed: &[i8],
    out: &mut [f32],
) {
    match kind {
        // SAFETY: reached only through the VNNI table, which `kernels`
        // hands out once CPUID shows AVX-512 VNNI, BW and VL.
        BatchKind::Q4K => unsafe { q4_k(w, row_bytes, acts, packed, out) },
        // SAFETY: as Q4_K: the VNNI table alone reaches this.
        BatchKind::Q6K => unsafe { super::x86_vnni_q6::q6_k(w, row_bytes, acts, packed, out) },
        _ => {
            let rows = w.chunks_exact(row_bytes).zip(out.chunks_exact_mut(acts.len().max(1)));
            for (row, o) in rows.take(T) {
                super::x86_avx2_batch::batch(&super::x86_vnni::VNNI, kind, row, acts, o);
            }
        }
    }
}
