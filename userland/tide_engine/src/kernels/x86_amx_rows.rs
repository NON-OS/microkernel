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
//! Sixteen weight rows against a packed batch, sixteen activations at a
//! time. The tile sums of each block are exact; each row scales then apply in
//! sixteen lanes, one per activation, each lane making the roundings of
//! the shared `fold` steps in their order (no fused multiply-add), and the
//! block terms are added in block order, so each output has the bits its
//! row kernel gives. The values of Q8_0 are signed bytes as stored, so its
//! tiles load straight from the weights; the K-quants are in `x86_amx_k`.

use super::batch::ActRow;
use super::tiles::TILE_ROWS as T;
use super::x86_amx_tile::Tiles;
use crate::quant::q8_0;
use core::arch::x86_64::*;

/// The sixteen running sums of each weight row, one lane per activation.
pub(super) type Acc = [__m512; T];

/// Tile sums by weight row: lane n of row m is activation n.
pub(super) type Sums = [__m512i; T];

#[target_feature(enable = "avx512f")]
pub(super) fn sums(c: &[i32; T * T]) -> Sums {
    // SAFETY: row m is the sixteen i32 at 16 m, inside `c`; no alignment rule.
    core::array::from_fn(|m| unsafe { _mm512_loadu_si512(c[T * m..].as_ptr().cast()) })
}

/// `isum[m] += scale[m] * c[m]`, exact in i32 as the row kernels' sums.
#[target_feature(enable = "avx512f")]
pub(super) fn add_scaled(isum: &mut Sums, c: &[i32; T * T], scale: impl Fn(usize) -> i32) {
    for (m, s) in sums(c).into_iter().enumerate() {
        isum[m] = _mm512_add_epi32(isum[m], _mm512_mullo_epi32(s, _mm512_set1_epi32(scale(m))));
    }
}

/// The activations' value of `pick` in lanes, zero past the end of the group.
#[target_feature(enable = "avx512f")]
pub(super) fn per_act(group: &[ActRow], pick: impl Fn(&ActRow) -> f32) -> __m512 {
    let v: [f32; T] = core::array::from_fn(|n| group.get(n).map_or(0.0, &pick));
    // SAFETY: sixteen readable f32; no alignment rule.
    unsafe { _mm512_loadu_ps(v.as_ptr()) }
}

/// `acc + (w * da) * isum`: `fold::q8_0_term` added, and `fold::q6_k_step`
/// and the first half of `fold::q4_k_step`, lane by lane.
#[target_feature(enable = "avx512f")]
pub(super) fn plus(acc: __m512, isum: __m512i, w: f32, da: __m512) -> __m512 {
    let scale = _mm512_mul_ps(_mm512_set1_ps(w), da);
    _mm512_add_ps(acc, _mm512_mul_ps(_mm512_cvtepi32_ps(isum), scale))
}

/// A group sums, row by row, into `out` (row-major, `batch` per row).
#[target_feature(enable = "avx512f")]
pub(super) fn store(acc: &Acc, g: usize, count: usize, batch: usize, out: &mut [f32]) {
    for (m, row) in acc.iter().enumerate() {
        let mut v = [0f32; T];
        // SAFETY: `v` is sixteen writable f32; no alignment rule.
        unsafe { _mm512_storeu_ps(v.as_mut_ptr(), *row) };
        out[m * batch + T * g..][..count].copy_from_slice(&v[..count]);
    }
}

/// # Safety
/// The tile unit is granted (`Tiles::begin`) and AVX-512 present; `w`
/// holds sixteen rows of `row_bytes`, `packed` is `tiles::pack` of `acts`.
#[target_feature(enable = "avx512f,avx512bw,avx512vl")]
pub(super) unsafe fn q8_0(
    w: &[u8],
    row_bytes: usize,
    acts: &[ActRow],
    packed: &[i8],
    out: &mut [f32],
) {
    let blocks = row_bytes / q8_0::BLOCK;
    let len = q8_0::QK * blocks;
    // SAFETY: the contract of the caller.
    let tiles = unsafe { Tiles::begin(32) };
    let mut c = [0i32; T * T];
    for (g, group) in acts.chunks(T).enumerate() {
        let mut acc: Acc = [_mm512_setzero_ps(); T];
        for b in 0..blocks {
            // SAFETY: the block b of row m is bytes 34 b + 2 .. 34 b + 34 of row m,
            // inside the sixteen rows; the block b of the group is 512 packed bytes.
            unsafe {
                let a = w.as_ptr().add(q8_0::BLOCK * b + 2);
                tiles.product(a, row_bytes, packed.as_ptr().add(T * (g * len + 32 * b)), &mut c);
            }
            let da = per_act(group, |a| a.d[b]);
            for (m, s) in sums(&c).into_iter().enumerate() {
                let dw = q8_0::scale(&w[m * row_bytes + q8_0::BLOCK * b..]);
                acc[m] = plus(acc[m], s, dw, da);
            }
        }
        store(&acc, g, group.len(), acts.len(), out);
    }
}
