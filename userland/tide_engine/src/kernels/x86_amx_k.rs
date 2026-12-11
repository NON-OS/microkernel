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
//! The K-quants' sixteen rows against a packed batch. Their values are
//! unpacked to signed bytes once per task, and the scales of each row read once
//! per task, both then serving every group of sixteen activations. A
//! sub-block tile sums are scaled per row in integers, exactly, and each
//! block folds as `x86_amx_rows` folds, so the bits are the row kernels'.

use super::batch::ActRow;
use super::tiles::TILE_ROWS as T;
use super::x86_amx::Tiles;
use super::x86_amx_rows::{add_scaled, per_act, plus, store, Acc, Sums};
use crate::quant::{q4_k, q6_k};
use alloc::vec;
use alloc::vec::Vec;
use core::arch::x86_64::*;

/// Sixteen rows' values as signed bytes, 256 per block, and each block
/// row facts (`read`), block-major: `facts[T b + m]`.
fn unpacked<F>(
    w: &[u8],
    row_bytes: usize,
    block: usize,
    unpack: impl Fn(&[u8], &mut [i8]),
    read: impl Fn(&[u8]) -> F,
) -> (Vec<i8>, Vec<F>) {
    let blocks = row_bytes / block;
    let mut q = vec![0i8; T * 256 * blocks];
    let mut facts = Vec::with_capacity(T * blocks);
    for b in 0..blocks {
        for m in 0..T {
            let blk = &w[m * row_bytes + block * b..m * row_bytes + block * (b + 1)];
            unpack(blk, &mut q[m * 256 * blocks + 256 * b..][..256]);
            facts.push(read(blk));
        }
    }
    (q, facts)
}

/// # Safety
/// As `x86_amx_rows::q8_0`.
#[target_feature(enable = "avx512f,avx512bw,avx512vl")]
pub(super) unsafe fn q4_k(
    w: &[u8],
    row_bytes: usize,
    acts: &[ActRow],
    packed: &[i8],
    out: &mut [f32],
) {
    let blocks = row_bytes / q4_k::BLOCK;
    let len = 256 * blocks;
    let (q, facts) = unpacked(
        w,
        row_bytes,
        q4_k::BLOCK,
        |b, d| d.iter_mut().zip(q4_k::unpack(b)).for_each(|(o, v)| *o = v as i8),
        |b| (q4_k::scales_mins(&b[4..16]), q4_k::multipliers(b)),
    );
    // SAFETY: the contract of the caller.
    let tiles = unsafe { Tiles::begin(32) };
    let mut c = [0i32; T * T];
    for (g, group) in acts.chunks(T).enumerate() {
        let mut acc: Acc = [_mm512_setzero_ps(); T];
        for b in 0..blocks {
            let rows = &facts[T * b..T * (b + 1)];
            let mut isum: Sums = [_mm512_setzero_si512(); T];
            for s in 0..8 {
                let at = 256 * b + 32 * s;
                // SAFETY: sixteen rows of `len` unpacked values; the group
                // values at..at + 32 are 512 packed bytes.
                unsafe {
                    let b = packed.as_ptr().add(T * (g * len + at));
                    tiles.product(q.as_ptr().add(at).cast(), len, b, &mut c)
                };
                add_scaled(&mut isum, &c, |m| rows[m].0 .0[s] as i32);
            }
            // Each minimum covers two groups of 16: their sums in pairs,
            // the -= half of `fold::q4_k_step`, lane by lane.
            let pairs: [__m512i; 8] = core::array::from_fn(|j| {
                let v: [i32; T] = core::array::from_fn(|n| {
                    group.get(n).map_or(0, |a| {
                        a.bsums[16 * b + 2 * j] as i32 + a.bsums[16 * b + 2 * j + 1] as i32
                    })
                });
                // SAFETY: sixteen readable i32; no alignment rule.
                unsafe { _mm512_loadu_si512(v.as_ptr().cast()) }
            });
            let da = per_act(group, |a| a.d[b]);
            for (m, row) in acc.iter_mut().enumerate() {
                let ((_, mn), (dw, mw)) = rows[m];
                let mut imin = _mm512_setzero_si512();
                for (j, pair) in pairs.iter().enumerate() {
                    imin = _mm512_add_epi32(
                        imin,
                        _mm512_mullo_epi32(*pair, _mm512_set1_epi32(mn[j] as i32)),
                    );
                }
                let taken =
                    _mm512_mul_ps(_mm512_cvtepi32_ps(imin), _mm512_mul_ps(_mm512_set1_ps(mw), da));
                *row = _mm512_sub_ps(plus(*row, isum[m], dw, da), taken);
            }
        }
        store(&acc, g, group.len(), acts.len(), out);
    }
}

/// # Safety
/// As `x86_amx_rows::q8_0`.
#[target_feature(enable = "avx512f,avx512bw,avx512vl")]
pub(super) unsafe fn q6_k(
    w: &[u8],
    row_bytes: usize,
    acts: &[ActRow],
    packed: &[i8],
    out: &mut [f32],
) {
    let blocks = row_bytes / q6_k::BLOCK;
    let len = 256 * blocks;
    let (q, facts) = unpacked(
        w,
        row_bytes,
        q6_k::BLOCK,
        |b, d| d.copy_from_slice(&q6_k::unpack(b)),
        |b| (core::array::from_fn::<i32, 16, _>(|s| b[192 + s] as i8 as i32), q6_k::multiplier(b)),
    );
    // SAFETY: the contract of the caller.
    let tiles = unsafe { Tiles::begin(16) };
    let mut c = [0i32; T * T];
    for (g, group) in acts.chunks(T).enumerate() {
        let mut acc: Acc = [_mm512_setzero_ps(); T];
        for b in 0..blocks {
            let rows = &facts[T * b..T * (b + 1)];
            let mut isum: Sums = [_mm512_setzero_si512(); T];
            for s in 0..16 {
                let at = 256 * b + 16 * s;
                // SAFETY: as in `q4_k`, sixteen values and 256 packed bytes.
                unsafe {
                    let b = packed.as_ptr().add(T * (g * len + at));
                    tiles.product(q.as_ptr().add(at).cast(), len, b, &mut c)
                };
                add_scaled(&mut isum, &c, |m| rows[m].0[s]);
            }
            let da = per_act(group, |a| a.d[b]);
            for (m, row) in acc.iter_mut().enumerate() {
                *row = plus(*row, isum[m], rows[m].1, da);
            }
        }
        store(&acc, g, group.len(), acts.len(), out);
    }
}
