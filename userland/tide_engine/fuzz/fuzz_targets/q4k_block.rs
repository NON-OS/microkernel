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

//! Q4_K blocks of any bytes. The first byte gives the rows (1 to 16), the
//! activations (1 to 8) and the blocks a row (1 to 4); the second scales
//! the activations; the rest, repeated as needed, are the weight rows and
//! then the activations' values. Then:
//! - a row widened to f32 has the bits of ggml reference decode
//!   (`dequantize_row_q4_K`, written out below from its layout);
//! - every class this CPU runs, row by row, batched and sixteen rows at a
//!   time by tiles, gives the bits of the scalar class for every row and
//!   activation (NaN against NaN when a multiplier is NaN or infinite).

#![no_main]

use libfuzzer_sys::fuzz_target;
use tide_engine::kernels::{pack, Kernels, SCALAR, TILE_ROWS};
use tide_engine::quant::{dequantize_row, f16_to_f32, Act, GgmlType};
use tide_engine::CpuClass;

const BLOCK: usize = 144;

/// the get_scale_min_k4 of ggml: sub-block j scale and minimum.
fn scale_min(j: usize, q: &[u8]) -> (u8, u8) {
    if j < 4 {
        (q[j] & 63, q[j + 4] & 63)
    } else {
        ((q[j + 4] & 0xF) | ((q[j - 4] >> 6) << 4), (q[j + 4] >> 4) | ((q[j] >> 6) << 4))
    }
}

/// the dequantize_row_q4_K of ggml over one block.
fn reference(b: &[u8], y: &mut Vec<f32>) {
    let d = f16_to_f32(u16::from_le_bytes([b[0], b[1]]));
    let min = f16_to_f32(u16::from_le_bytes([b[2], b[3]]));
    let (scales, qs) = (&b[4..16], &b[16..BLOCK]);
    for j in 0..4 {
        let (sc, m) = scale_min(2 * j, scales);
        let (d1, m1) = (d * sc as f32, min * m as f32);
        let (sc, m) = scale_min(2 * j + 1, scales);
        let (d2, m2) = (d * sc as f32, min * m as f32);
        let q = &qs[32 * j..32 * j + 32];
        y.extend(q.iter().map(|v| d1 * (v & 0xF) as f32 - m1));
        y.extend(q.iter().map(|v| d2 * (v >> 4) as f32 - m2));
    }
}

fn same(a: f32, b: f32) -> bool {
    a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan())
}

fn classes() -> impl Iterator<Item = &'static Kernels> {
    CpuClass::ALL.iter().filter_map(|c| tide_bench::table(*c))
}

fuzz_target!(|input: &[u8]| {
    let [shape, scale, rest @ ..] = input else { return };
    if rest.is_empty() {
        return;
    }
    let (rows, acts, blocks) =
        (1 + (shape & 15) as usize, 1 + (shape >> 4 & 7) as usize, 1 + (shape >> 7) as usize * 3);
    let (row_bytes, len) = (blocks * BLOCK, blocks * 256);
    let mut bytes = rest.iter().copied().cycle();
    let w: Vec<u8> = bytes.by_ref().take(rows * row_bytes).collect();
    let step = f32::from(*scale) / 4096.0;
    let acts: Vec<Act> = (0..acts)
        .map(|_| {
            let x: Vec<f32> = bytes.by_ref().take(len).map(|b| f32::from(b as i8) * step).collect();
            Act::quantize(GgmlType::Q4K, &x)
        })
        .collect();
    for row in w.chunks_exact(row_bytes) {
        let (mut want, mut got) = (Vec::with_capacity(len), vec![0f32; len]);
        row.chunks_exact(BLOCK).for_each(|b| reference(b, &mut want));
        dequantize_row(GgmlType::Q4K, row, &mut got);
        assert!(want.iter().zip(&got).all(|(a, b)| same(*a, *b)), "dequantize differs from ggml's");
    }
    let want: Vec<f32> = w
        .chunks_exact(row_bytes)
        .flat_map(|row| acts.iter().map(|a| a.dot(&SCALAR, row)).collect::<Vec<_>>())
        .collect();
    let (kind, act_rows) = Act::rows(&acts).expect("Q4_K activations batch");
    let packed = pack(&act_rows, len);
    for k in classes() {
        for (r, row) in w.chunks_exact(row_bytes).enumerate() {
            for (a, act) in acts.iter().enumerate() {
                assert!(
                    same(act.dot(k, row), want[r * acts.len() + a]),
                    "{:?} row {r} act {a}",
                    k.class
                );
            }
            let mut out = vec![0f32; acts.len()];
            k.batch(kind, row, &act_rows, &mut out);
            let at = r * acts.len();
            assert!(
                out.iter().zip(&want[at..]).all(|(x, y)| same(*x, *y)),
                "{:?} batch row {r}",
                k.class
            );
        }
        if rows == TILE_ROWS {
            let mut out = vec![0f32; TILE_ROWS * acts.len()];
            k.rows16(kind, &w, row_bytes, &act_rows, &packed, &mut out);
            assert!(out.iter().zip(&want).all(|(x, y)| same(*x, *y)), "{:?} rows16", k.class);
        }
    }
});
