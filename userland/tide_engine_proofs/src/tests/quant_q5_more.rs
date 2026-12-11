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
//! Q4_0, Q5_1 and Q5_K rows against their activations: each block
//! integer sums are exact and added as the term of the format says, a Q5_K
//! block with no fifth bits is the Q4_K block it otherwise is, the result
//! is the dequantized row dot product to the precision of f32, and every
//! class this CPU runs gives the same bits, run after run.

use crate::quants::k_blocks;
use crate::rng::Rng;
use tide_engine::kernels::{Kernels, SCALAR};
use tide_engine::quant::{dequantize_row, f16_to_f32, f32_to_f16, Act, GgmlType};
use tide_engine::CpuClass;

/// Blocks of `values` (32 each) under scale `d` and, for Q5_1, minimum `m`.
fn pack(ty: GgmlType, values: &[u8], d: f32, m: f32) -> Vec<u8> {
    let mut out = Vec::new();
    for b in values.chunks(32) {
        out.extend_from_slice(&f32_to_f16(d).to_le_bytes());
        if ty == GgmlType::Q5_1 {
            out.extend_from_slice(&f32_to_f16(m).to_le_bytes());
            let qh = b.iter().enumerate().fold(0u32, |h, (j, v)| h | (((*v as u32) >> 4) << j));
            out.extend_from_slice(&qh.to_le_bytes());
        }
        out.extend((0..16).map(|j| (b[j] & 15) | ((b[j + 16] & 15) << 4)));
    }
    out
}

fn every_class_agrees(act: &Act, row: &[u8], what: &str) -> u32 {
    let want = act.dot(&SCALAR, row).to_bits();
    let mut ran = 0;
    for class in CpuClass::ALL {
        if let Some(k) = crate::cpu::table(*class) {
            let k: &Kernels = k;
            assert_eq!(act.dot(k, row).to_bits(), want, "{:?} {what}", k.class);
            assert_eq!(act.dot(k, row).to_bits(), want, "{:?} {what} again", k.class);
            ran += 1;
        }
    }
    assert!(ran >= 1);
    want
}

/// The dequantized row against the values of the activation, in f64.
fn near(ty: GgmlType, act: &Act, row: &[u8], n: usize, got: f32) {
    let mut w = vec![0f32; n];
    dequantize_row(ty, row, &mut w);
    let (d, qs, per) = match act {
        Act::Q8_0 { d, qs, .. } => (d, qs, 32),
        Act::Q8K { d, qs, .. } => (d, qs, 256),
        _ => unreachable!(),
    };
    let want: f64 = (0..n).map(|i| w[i] as f64 * (d[i / per] * qs[i] as f32) as f64).sum();
    let scale: f64 = (0..n).map(|i| (w[i] as f64 * (d[i / per] * qs[i] as f32) as f64).abs()).sum();
    assert!((got as f64 - want).abs() <= 1e-5 * scale.max(1e-30), "{ty:?}: {got} against {want}");
}

#[test]
fn q4_0_and_q5_1_terms() {
    let mut r = Rng(31);
    for blocks in [1usize, 3, 8, 9] {
        let n = 32 * blocks;
        let x = r.floats(n, 2.0);
        let (d, m) = (0.0071f32, -0.093f32);
        let (dh, mh) = (f16_to_f32(f32_to_f16(d)), f16_to_f32(f32_to_f16(m)));
        for (ty, top, less) in [(GgmlType::Q4_0, 16u8, 8i32), (GgmlType::Q5_1, 32, 0)] {
            let v: Vec<u8> = r.bytes(n).iter().map(|b| b % top).collect();
            let row = pack(ty, &v, d, m);
            let act = Act::quantize(ty, &x);
            let Act::Q8_0 { d: da, qs, .. } = &act else { panic!("a Q8_0 activation") };
            let mut want = 0f32;
            for (b, da) in da.iter().enumerate() {
                let at = 32 * b..32 * (b + 1);
                let isum: i32 = at.clone().map(|i| (v[i] as i32 - less) * qs[i] as i32).sum();
                // One term a block: the part of the minimum is rounded into it
                // before it is added.
                let mut term = isum as f32 * (dh * da);
                if ty == GgmlType::Q5_1 {
                    term += mh * (da * at.map(|i| qs[i] as i32).sum::<i32>() as f32);
                }
                want += term;
            }
            let got = every_class_agrees(&act, &row, &format!("{ty:?} {blocks}"));
            assert_eq!(got, want.to_bits(), "{ty:?} {blocks}");
            near(ty, &act, &row, n, f32::from_bits(got));
        }
    }
}

#[test]
fn q5_k_is_q4_k_with_a_fifth_bit() {
    let mut r = Rng(32);
    for supers in [1usize, 2, 5] {
        let n = 256 * supers;
        let q4 = k_blocks(&mut r, n, 144, &[0, 2]);
        let x = r.floats(n, 2.0);
        // The same multipliers, scales and low bits, with no fifth bits.
        let q5: Vec<u8> =
            q4.chunks_exact(144).flat_map(|b| [&b[..16], &[0u8; 32], &b[16..]].concat()).collect();
        let (a4, a5) = (Act::quantize(GgmlType::Q4K, &x), Act::quantize(GgmlType::Q5K, &x));
        let plain = every_class_agrees(&a5, &q5, &format!("Q5_K {supers}"));
        assert_eq!(plain, a4.dot(&SCALAR, &q4).to_bits(), "no fifth bits: Q4_K's bits");
        let high = k_blocks(&mut r, n, 176, &[0, 2]);
        let got = every_class_agrees(&a5, &high, &format!("Q5_K {supers} high"));
        near(GgmlType::Q5K, &a5, &high, n, f32::from_bits(got));
    }
}

#[test]
fn the_new_rows_meet_activations_one_at_a_time() {
    let x = Rng(33).floats(64, 1.0);
    for ty in [GgmlType::Q4_0, GgmlType::Q5_1, GgmlType::Q5K] {
        let acts = [Act::quantize(ty, &x[..ty.block().0.min(64)])];
        assert!(Act::rows(&acts).is_none(), "{ty:?}: no class batches it");
    }
}
