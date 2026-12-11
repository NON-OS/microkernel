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
//! Q5_0 rows: values packed as the format says come back as written, less
//! 16, and the dot product of a row is its blocks' exact integer sums, one float
//! term each, added in block order.

use crate::quants_q5::q5_0;
use crate::rng::Rng;
use tide_engine::kernels::SCALAR;
use tide_engine::quant::{dequantize_row, f16_to_f32, f32_to_f16, Act, GgmlType};

#[test]
fn values_and_dot() {
    let mut r = Rng(5);
    let five: Vec<u8> = r.bytes(128).iter().map(|b| b % 32).collect();
    let d = 0.0123f32;
    let row = q5_0(&five, d);
    assert_eq!(
        (GgmlType::from_u32(6), GgmlType::Q5_0.row_bytes(128)),
        (Some(GgmlType::Q5_0), Some(88))
    );
    assert_eq!(row.len(), 88);
    let dh = f16_to_f32(f32_to_f16(d));
    let mut w = vec![0f32; 128];
    dequantize_row(GgmlType::Q5_0, &row, &mut w);
    for (v, f) in w.iter().zip(&five) {
        assert_eq!(*v, dh * (*f as f32 - 16.0));
    }
    let x = r.floats(128, 2.0);
    let act = Act::quantize(GgmlType::Q5_0, &x);
    let Act::Q8_0 { ty: GgmlType::Q5_0, d: da, qs } = &act else {
        panic!("a Q8_0 activation for Q5_0")
    };
    let mut want = 0f32;
    for b in 0..4 {
        let isum: i32 =
            (0..32).map(|j| (five[32 * b + j] as i32 - 16) * qs[32 * b + j] as i32).sum();
        want += isum as f32 * (dh * da[b]);
    }
    assert_eq!(act.dot(&SCALAR, &row).to_bits(), want.to_bits());
}
