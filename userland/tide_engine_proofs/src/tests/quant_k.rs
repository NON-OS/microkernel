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
//! Q4_K and Q6_K read as the reference dequantizers of ggml read them, written
//! out again here from the layout, and their dot products as the blocks'
//! exact integer sums under the block multipliers.

use crate::quants::k_blocks;
use crate::rng::Rng;
use tide_engine::kernels::SCALAR;
use tide_engine::quant::{dequantize_row, f16_to_f32, Act, GgmlType};

fn half(b: &[u8], at: usize) -> f32 {
    f16_to_f32(u16::from_le_bytes([b[at], b[at + 1]]))
}

/// the get_scale_min_k4 of ggml.
fn scale_min(j: usize, q: &[u8]) -> (u8, u8) {
    if j < 4 {
        (q[j] & 63, q[j + 4] & 63)
    } else {
        ((q[j + 4] & 0xF) | ((q[j - 4] >> 6) << 4), (q[j + 4] >> 4) | ((q[j] >> 6) << 4))
    }
}

/// Q4_K values as (scale, min, quant) per element, in the loop order of ggml.
fn q4k_parts(b: &[u8]) -> Vec<(u8, u8, u8)> {
    let mut out = Vec::new();
    let (mut is, mut q) = (0, &b[16..]);
    for _ in 0..4 {
        let (s1, m1) = scale_min(is, &b[4..16]);
        let (s2, m2) = scale_min(is + 1, &b[4..16]);
        (0..32).for_each(|l| out.push((s1, m1, q[l] & 0xF)));
        (0..32).for_each(|l| out.push((s2, m2, q[l] >> 4)));
        q = &q[32..];
        is += 2;
    }
    out
}

/// Q6_K values as (scale, quant) per element, in the loop order of ggml.
fn q6k_parts(b: &[u8]) -> Vec<(i8, i8)> {
    let mut out = vec![(0, 0); 256];
    for n in 0..2 {
        let (ql, qh, sc) = (&b[64 * n..], &b[128 + 32 * n..], &b[192 + 8 * n..]);
        for l in 0..32 {
            let is = l / 16;
            let q = [
                ((ql[l] & 0xF) | ((qh[l] & 3) << 4)) as i8 - 32,
                ((ql[l + 32] & 0xF) | (((qh[l] >> 2) & 3) << 4)) as i8 - 32,
                ((ql[l] >> 4) | (((qh[l] >> 4) & 3) << 4)) as i8 - 32,
                ((ql[l + 32] >> 4) | (((qh[l] >> 6) & 3) << 4)) as i8 - 32,
            ];
            for (k, qv) in q.iter().enumerate() {
                out[128 * n + l + 32 * k] = (sc[is + 2 * k] as i8, *qv);
            }
        }
    }
    out
}

#[test]
fn q4_k_dequantizes_and_dots_as_the_layout_says() {
    let mut r = Rng(4);
    let row = k_blocks(&mut r, 512, 144, &[0, 2]);
    let mut got = vec![0f32; 512];
    dequantize_row(GgmlType::Q4K, &row, &mut got);
    let x = r.floats(512, 1.5);
    let act = Act::quantize(GgmlType::Q4K, &x);
    let Act::Q8K { d, qs, .. } = &act else { unreachable!() };
    let mut want = 0f32;
    for (b, blk) in row.chunks(144).enumerate() {
        let (dw, mw) = (half(blk, 0), half(blk, 2));
        let parts = q4k_parts(blk);
        let (mut isum, mut imin) = (0i32, 0i32);
        for (j, (s, m, q)) in parts.iter().enumerate() {
            assert_eq!(got[b * 256 + j], dw * *s as f32 * *q as f32 - mw * *m as f32);
            isum += *s as i32 * *q as i32 * qs[b * 256 + j] as i32;
            imin += *m as i32 * qs[b * 256 + j] as i32;
        }
        want += (dw * d[b]) * isum as f32;
        want -= (mw * d[b]) * imin as f32;
    }
    assert_eq!(act.dot(&SCALAR, &row).to_bits(), want.to_bits());
}

#[test]
fn q6_k_dequantizes_and_dots_as_the_layout_says() {
    let mut r = Rng(5);
    let row = k_blocks(&mut r, 512, 210, &[208]);
    let mut got = vec![0f32; 512];
    dequantize_row(GgmlType::Q6K, &row, &mut got);
    let x = r.floats(512, 1.5);
    let act = Act::quantize(GgmlType::Q6K, &x);
    let Act::Q8K { d, qs, .. } = &act else { unreachable!() };
    let mut want = 0f32;
    for (b, blk) in row.chunks(210).enumerate() {
        let dw = half(blk, 208);
        let mut isum = 0i32;
        for (j, (s, q)) in q6k_parts(blk).iter().enumerate() {
            assert_eq!(got[b * 256 + j], dw * *s as f32 * *q as f32);
            isum += *s as i32 * *q as i32 * qs[b * 256 + j] as i32;
        }
        want += (dw * d[b]) * isum as f32;
    }
    assert_eq!(act.dot(&SCALAR, &row).to_bits(), want.to_bits());
}
