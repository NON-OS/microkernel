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
//! Q2_K and Q3_K rows against their Q8_K activations: the result is the
//! dequantized the dot product of the row the precision of to f32, and every class this
//! CPU runs gives the same bits, run after run.

use crate::quants::k_blocks;
use crate::rng::Rng;
use tide_engine::kernels::SCALAR;
use tide_engine::quant::{dequantize_row, Act, GgmlType};
use tide_engine::CpuClass;

fn check(ty: GgmlType, row: &[u8], x: &[f32]) {
    let act = Act::quantize(ty, x);
    let want = act.dot(&SCALAR, row);
    for class in CpuClass::ALL {
        if let Some(k) = crate::cpu::table(*class) {
            assert_eq!(act.dot(k, row).to_bits(), want.to_bits(), "{ty:?} {class:?}");
        }
    }
    let n = x.len();
    let mut w = vec![0f32; n];
    dequantize_row(ty, row, &mut w);
    let Act::Q8K { d, qs, .. } = &act else { unreachable!() };
    let terms = (0..n).map(|i| w[i] as f64 * (d[i / 256] * qs[i] as f32) as f64);
    let (sum, scale) = terms.fold((0f64, 0f64), |(s, a), t| (s + t, a + t.abs()));
    assert!((want as f64 - sum).abs() <= 1e-5 * scale.max(1e-30), "{ty:?}: {want} against {sum}");
}

#[test]
fn q2_k_and_q3_k_rows_are_their_dequantized_dot_products() {
    let mut r = Rng(97);
    for blocks in [1usize, 3, 8] {
        let n = 256 * blocks;
        let x = r.floats(n, 2.0);
        check(GgmlType::Q2K, &k_blocks(&mut r, n, 84, &[80, 82]), &x);
        check(GgmlType::Q3K, &k_blocks(&mut r, n, 110, &[108]), &x);
    }
}
