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
//! Weight rows for timing kernels: bytes that read as blocks of a format,
//! The integer block sums of the wasm simd128 class, sixteen bytes at a
//! time: each byte widened to i16, pairs multiplied and added into i32
//! lanes (i32x4.dot_i16x8), exact as the scalar sums are.

use crate::quant::{q4_k, q6_k};
use core::arch::wasm32::*;

/// Sixteen bytes from the front of `b`.
#[inline(always)]
fn load(b: &[u8]) -> v128 {
    let b = &b[..16];
    // SAFETY: `b` is sixteen readable bytes; v128.load has no alignment rule.
    unsafe { v128_load(b.as_ptr().cast()) }
}

/// Sixteen signed bytes from the front of `a`.
#[inline(always)]
fn load_i8(a: &[i8]) -> v128 {
    let a = &a[..16];
    // SAFETY: `a` is sixteen readable bytes; v128.load has no alignment rule.
    unsafe { v128_load(a.as_ptr().cast()) }
}

/// `acc` plus the products of sixteen signed byte pairs, in i32 lanes.
#[inline(always)]
fn dot16(acc: v128, w: v128, a: v128) -> v128 {
    let lo = i32x4_dot_i16x8(i16x8_extend_low_i8x16(w), i16x8_extend_low_i8x16(a));
    let hi = i32x4_dot_i16x8(i16x8_extend_high_i8x16(w), i16x8_extend_high_i8x16(a));
    i32x4_add(acc, i32x4_add(lo, hi))
}

#[inline(always)]
fn hsum(v: v128) -> i32 {
    let s = i32x4_add(v, i32x4_shuffle::<2, 3, 0, 1>(v, v));
    i32x4_extract_lane::<0>(i32x4_add(s, i32x4_shuffle::<1, 0, 3, 2>(s, s)))
}

pub(super) fn q8_0_isum(w: &[u8], a: &[i8]) -> i32 {
    hsum(dot16(dot16(i32x4_splat(0), load(&w[2..]), load_i8(a)), load(&w[18..]), load_i8(&a[16..])))
}

/// `q4_k::block_isums`: run c of the nibble bytes holds sub-block 2c in its
/// low nibbles and 2c + 1 in its high ones.
pub(super) fn q4_k_isums(w: &[u8], a: &[i8], bsums: &[i16]) -> (i32, i32) {
    let (sc, mn) = q4_k::scales_mins(&w[4..16]);
    let low = u8x16_splat(0x0f);
    let mut isum = 0i32;
    for c in 0..4 {
        let (b0, b1) = (load(&w[16 + 32 * c..]), load(&w[32 + 32 * c..]));
        let halves = [(v128_and(b0, low), v128_and(b1, low)), (u8x16_shr(b0, 4), u8x16_shr(b1, 4))];
        for (h, (q0, q1)) in halves.into_iter().enumerate() {
            let at = &a[64 * c + 32 * h..];
            let p = hsum(dot16(dot16(i32x4_splat(0), q0, load_i8(at)), q1, load_i8(&at[16..])));
            isum += sc[2 * c + h] as i32 * p;
        }
    }
    let imin = (0..16).map(|g| bsums[g] as i32 * mn[g / 2] as i32).sum();
    (isum, imin)
}

/// `q6_k::block_isum`, sixteen values a group.
pub(super) fn q6_k_isum(w: &[u8], a: &[i8]) -> i32 {
    let q = q6_k::unpack(w);
    let mut isum = 0i32;
    for (g, s) in q6_k::scales(w).enumerate() {
        let v = &q[16 * g..16 * g + 16];
        // SAFETY: sixteen readable i8; v128.load has no alignment rule.
        let qv = unsafe { v128_load(v.as_ptr().cast()) };
        isum += s * hsum(dot16(i32x4_splat(0), qv, load_i8(&a[16 * g..])));
    }
    isum
}

/// `q5_0::block_isum`: value j has its fifth bit in bit j of the word at
/// bytes 2 to 5, spread to its lane by a swizzle and a mask compare.
pub(super) fn q5_0_isum(w: &[u8], a: &[i8]) -> i32 {
    let qh = load(&w[2..18]);
    let bits = u8x16(1, 2, 4, 8, 16, 32, 64, 128, 1, 2, 4, 8, 16, 32, 64, 128);
    let fifth = |pick: v128| {
        let byte = i8x16_swizzle(qh, pick);
        v128_and(i8x16_eq(v128_and(byte, bits), bits), u8x16_splat(0x10))
    };
    let (lo_at, hi_at) = (
        u8x16(0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1),
        u8x16(2, 2, 2, 2, 2, 2, 2, 2, 3, 3, 3, 3, 3, 3, 3, 3),
    );
    let qs = load(&w[6..22]);
    let sixteen = i8x16_splat(16);
    let lo = i8x16_sub(v128_or(v128_and(qs, u8x16_splat(0x0f)), fifth(lo_at)), sixteen);
    let hi = i8x16_sub(v128_or(u8x16_shr(qs, 4), fifth(hi_at)), sixteen);
    hsum(dot16(dot16(i32x4_splat(0), lo, load_i8(a)), hi, load_i8(&a[16..])))
}
