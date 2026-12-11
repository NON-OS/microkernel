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
//! Activations made ready for K-quant weights on every class this CPU
//! runs (`Act::quantize_on`) give `Act::quantize` bits: blocks of
//! ordinary values, of one sign, of zeros and negative zeros, of
//! subnormals, with a tie for the largest magnitude, and with a NaN or an
//! infinity, which the vector paths hand to the scalar code.

use crate::rng::Rng;
use tide_engine::quant::{Act, GgmlType};
use tide_engine::CpuClass;

const QK: usize = 256;

/// One block of each case, then a run of ordinary blocks.
fn cases(r: &mut Rng) -> Vec<f32> {
    let mut x = Vec::new();
    x.extend(r.floats(QK, 3.0));
    x.extend(r.floats(QK, 1.0).iter().map(|v| v.abs()));
    x.extend((0..QK).map(|i| if i % 2 == 0 { 0.0 } else { -0.0 }));
    x.extend(r.floats(QK, 1e-39));
    let mut tie = r.floats(QK, 1.0);
    (tie[17], tie[200]) = (2.5, -2.5);
    x.extend(tie);
    let mut nan = r.floats(QK, 1.0);
    nan[99] = f32::NAN;
    x.extend(nan);
    let mut inf = r.floats(QK, 1.0);
    inf[3] = f32::NEG_INFINITY;
    x.extend(inf);
    x.extend(r.floats(8 * QK, 40.0));
    x
}

fn parts(a: &Act) -> (Vec<u32>, Vec<i8>, Vec<i16>) {
    match a {
        Act::Q8K { d, qs, bsums, .. } => {
            (d.iter().map(|v| v.to_bits()).collect(), qs.clone(), bsums.clone())
        }
        _ => panic!("a K-quant activation"),
    }
}

#[test]
fn every_class_quantizes_as_scalar() {
    let mut r = Rng(91);
    let mut ran = 0;
    for _ in 0..20 {
        let x = cases(&mut r);
        let want = parts(&Act::quantize(GgmlType::Q4K, &x));
        for class in CpuClass::ALL {
            let Some(k) = crate::cpu::table(*class) else { continue };
            assert_eq!(parts(&Act::quantize_on(k, GgmlType::Q4K, &x)), want, "{class:?}");
            ran += 1;
        }
    }
    assert!(ran > 0);
}
