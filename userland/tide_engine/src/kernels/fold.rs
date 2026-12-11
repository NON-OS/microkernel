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
//! The float side of the dot product of each row, written once and expanded into
//! the kernel of every class, so no class can add its block terms differently.
//! Each takes the class exact integer block sums as an expression over
//! the weight bytes of the block `$w` and activation values `$a`. The batched
//! kernels call the same per-block steps, block by block for each row.

/// Q8_0: one term per 32 values, in block order.
macro_rules! fold_q8_0 {
    ($row:expr, $d:expr, $qs:expr, |$w:ident, $a:ident| $isum:expr) => {{
        let mut acc = 0f32;
        for (($w, da), $a) in $row.chunks_exact(34).zip($d).zip($qs.chunks_exact(32)) {
            acc += $crate::kernels::fold::q8_0_term($isum, $crate::quant::q8_0::scale($w), *da);
        }
        acc
    }};
}

/// Q4_K: the scaled sum, then the minimums, per 256 values, in block order.
macro_rules! fold_q5_0 {
    ($row:expr, $d:expr, $qs:expr, |$w:ident, $a:ident| $isum:expr) => {{
        let mut acc = 0f32;
        for (($w, da), $a) in $row.chunks_exact(22).zip($d).zip($qs.chunks_exact(32)) {
            acc += $crate::kernels::fold::q8_0_term($isum, $crate::quant::q5_0::scale($w), *da);
        }
        acc
    }};
}

macro_rules! fold_q4_k {
    ($row:expr, $d:expr, $qs:expr, $bsums:expr, |$w:ident, $a:ident, $s:ident| $isums:expr) => {
        fold_q4_k!($row, $d, $qs, $bsums, $crate::quant::q4_k::multipliers, |$w, $a, $s| $isums)
    };
    ($row:expr, $d:expr, $qs:expr, $bsums:expr, $mult:path, |$w:ident, $a:ident, $s:ident| $isums:expr) => {{
        let mut acc = 0f32;
        let blocks = $row.chunks_exact(144).zip($qs.chunks_exact(256)).zip($bsums.chunks_exact(16));
        for ((($w, $a), $s), da) in blocks.zip($d) {
            let (isum, imin): (i32, i32) = $isums;
            let (dw, mw) = $mult($w);
            $crate::kernels::fold::q4_k_step(&mut acc, isum, imin, dw, mw, *da);
        }
        acc
    }};
}

/// Q6_K: one term per 256 values, in block order.
macro_rules! fold_q6_k {
    ($row:expr, $d:expr, $qs:expr, $bsums:expr, |$w:ident, $a:ident, $s:ident| $isum:expr) => {
        fold_q6_k!($row, $d, $qs, $bsums, $crate::quant::q6_k::multiplier, |$w, $a, $s| $isum)
    };
    ($row:expr, $d:expr, $qs:expr, $bsums:expr, $mult:path, |$w:ident, $a:ident, $s:ident| $isum:expr) => {{
        let mut acc = 0f32;
        let blocks = $row.chunks_exact(210).zip($qs.chunks_exact(256)).zip($bsums.chunks_exact(16));
        for ((($w, $a), $s), da) in blocks.zip($d) {
            let isum: i32 = $isum;
            $crate::kernels::fold::q6_k_step(&mut acc, isum, $mult($w), *da);
        }
        acc
    }};
}

/// The term of one Q8_0 block. A SIMD class computing eight at once must make
/// the same two roundings: the weight and activation scales multiplied,
/// then the sum of the block, widened to f32, times that.
#[inline(always)]
pub fn q8_0_term(isum: i32, dw: f32, da: f32) -> f32 {
    isum as f32 * (dw * da)
}

/// One Q4_K block added in: the scaled sum, then the minimums taken away.
#[inline(always)]
pub fn q4_k_step(acc: &mut f32, isum: i32, imin: i32, dw: f32, mw: f32, da: f32) {
    *acc += (dw * da) * isum as f32;
    *acc -= (mw * da) * imin as f32;
}

/// One Q6_K block added in.
#[inline(always)]
pub fn q6_k_step(acc: &mut f32, isum: i32, dw: f32, da: f32) {
    *acc += (dw * da) * isum as f32;
}

/// The final step of the attention dot product: eight lane sums added pairwise.
pub fn pairwise(l: [f32; 8]) -> f32 {
    ((l[0] + l[1]) + (l[2] + l[3])) + ((l[4] + l[5]) + (l[6] + l[7]))
}

pub(crate) use {fold_q4_k, fold_q5_0, fold_q6_k, fold_q8_0};
