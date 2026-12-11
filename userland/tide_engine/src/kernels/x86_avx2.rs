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
//! AVX2 (x86-64-v3): the row kernels over `x86_avx2_blocks`' block sums,
//! and the table of the class.

use super::fold::{fold_q4_k, fold_q6_k, q8_0_term};
use super::x86::{hsum256, lanes, load_ps};
use super::x86_avx2_blocks::q6::q6_k_isum;
use super::x86_avx2_blocks::{q4_k_isums, q8_0_lanes, sum8};
use super::Kernels;
use crate::quant::q8_0;
use core::arch::x86_64::*;
use tide_abi::CpuClass;

/// Eight blocks at a time: their sums, scales and terms formed in lanes,
/// each term as `fold::q8_0_term` forms it, then added in block order.
#[target_feature(enable = "avx2,f16c")]
fn q8_0_simd(row: &[u8], d: &[f32], qs: &[i8]) -> f32 {
    let blocks = d.len().min(row.len() / 34).min(qs.len() / 32);
    let mut acc = 0f32;
    for g in 0..blocks / 8 {
        super::x86::ahead(&row[272 * g..272 * (g + 1)]);
        let mut halves = [0u16; 8];
        let sums: [__m256i; 8] = core::array::from_fn(|j| {
            let b = 8 * g + j;
            let w = &row[34 * b..34 * b + 34];
            halves[j] = u16::from_le_bytes([w[0], w[1]]);
            q8_0_lanes(w, &qs[32 * b..])
        });
        // SAFETY: `halves` is eight readable u16, and the load has no alignment rule.
        let dw = _mm256_cvtph_ps(unsafe { _mm_loadu_si128(halves.as_ptr().cast()) });
        let scales = _mm256_mul_ps(dw, load_ps(&d[8 * g..]));
        let terms = _mm256_mul_ps(_mm256_cvtepi32_ps(sum8(sums)), scales);
        for t in lanes(terms) {
            acc += t;
        }
    }
    for b in blocks / 8 * 8..blocks {
        let w = &row[34 * b..34 * b + 34];
        acc += q8_0_term(hsum256(q8_0_lanes(w, &qs[32 * b..])), q8_0::scale(w), d[b]);
    }
    acc
}

#[target_feature(enable = "avx2,f16c")]
fn q4_k_simd(row: &[u8], d: &[f32], qs: &[i8], bsums: &[i16]) -> f32 {
    fold_q4_k!(row, d, qs, bsums, super::x86_f16::q4_k_multipliers, |w, a, s| {
        super::x86::ahead(w);
        q4_k_isums(w, a, s)
    })
}

#[target_feature(enable = "avx2,f16c")]
fn q6_k_simd(row: &[u8], d: &[f32], qs: &[i8], bsums: &[i16]) -> f32 {
    fold_q6_k!(row, d, qs, bsums, super::x86_f16::q6_k_multiplier, |w, a, s| {
        super::x86::ahead(w);
        q6_k_isum(w, a, s)
    })
}

// The table below is handed out only by `kernels`, after CPUID says AVX2 is
// present and the OS saves its registers, so these calls are sound.
pub(super) fn q8_0_row(row: &[u8], d: &[f32], qs: &[i8]) -> f32 {
    // SAFETY: reached only through AVX2, which `kernels` checked this CPU has.
    unsafe { q8_0_simd(row, d, qs) }
}

pub(super) fn q4_k_row(row: &[u8], d: &[f32], qs: &[i8], bsums: &[i16]) -> f32 {
    // SAFETY: q4_k_simd needs AVX2 and F16C; only tables `kernels` hands
    // out after CPUID shows both name this function.
    unsafe { q4_k_simd(row, d, qs, bsums) }
}

pub(super) fn q6_k_row(row: &[u8], d: &[f32], qs: &[i8], bsums: &[i16]) -> f32 {
    // SAFETY: q6_k_simd needs AVX2 and F16C; only tables `kernels` hands
    // out after CPUID shows both name this function.
    unsafe { q6_k_simd(row, d, qs, bsums) }
}

pub fn dot8(a: &[f32], b: &[f32]) -> f32 {
    // SAFETY: x86::dot8 needs AVX2 and FMA; only tables `kernels` hands out
    // after CPUID shows both name this function.
    unsafe { super::x86::dot8(a, b) }
}

pub(super) fn widen(h: &[u16], out: &mut [f32]) {
    // SAFETY: x86::widen needs AVX2 and F16C; only tables `kernels` hands
    // out after CPUID shows both name this function.
    unsafe { super::x86::widen(h, out) }
}

pub static AVX2: Kernels = Kernels {
    class: CpuClass::X86V3,
    q8_0: q8_0_row,
    q5_0: super::x86_q5::q5_0_row,
    q4_k: q4_k_row,
    q6_k: q6_k_row,
    dot8,
    widen,
    gate: super::x86_gate::gate,
    batch: super::x86_avx2_batch::batch,
    tiles: Some(super::x86_avx2_tile::rows),
    by_act: Some(super::x86_avx2_out::rows_by_act),
};
