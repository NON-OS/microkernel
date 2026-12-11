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
//! A batched kernel gives every activation the bits the single-row kernel
//! gives it, on every class this CPU runs, for any batch size.

use crate::quants::{k_blocks, q8_0};
use crate::quants_q5::q5_0;
use crate::rng::Rng;
use tide_engine::kernels::SCALAR;
use tide_engine::quant::{Act, GgmlType};
use tide_engine::CpuClass;

#[test]
fn batched_equals_one_by_one() {
    let mut r = Rng(31);
    let n = 512;
    let rows = [
        (GgmlType::Q8_0, q8_0(&r.floats(n, 0.6))),
        (GgmlType::Q5_0, q5_0(&r.bytes(n).iter().map(|b| b % 32).collect::<Vec<_>>(), 0.01)),
        (GgmlType::Q4K, k_blocks(&mut r, n, 144, &[0, 2])),
        (GgmlType::Q6K, k_blocks(&mut r, n, 210, &[208])),
    ];
    for (ty, row) in &rows {
        for batch in [1usize, 2, 7, 33] {
            let acts: Vec<Act> =
                (0..batch).map(|_| Act::quantize(*ty, &r.floats(n, 2.5))).collect();
            let want: Vec<u32> = acts.iter().map(|a| a.dot(&SCALAR, row).to_bits()).collect();
            let (kind, act_rows) = Act::rows(&acts).unwrap();
            for class in CpuClass::ALL {
                let Some(k) = crate::cpu::table(*class) else { continue };
                let mut out = vec![f32::NAN; batch];
                k.batch(kind, row, &act_rows, &mut out);
                let got: Vec<u32> = out.iter().map(|v| v.to_bits()).collect();
                assert_eq!(got, want, "{class:?} {ty:?} batch {batch}");
            }
        }
    }
    assert!(
        Act::rows(&[Act::quantize(GgmlType::F32, &[1.0; 4])]).is_none(),
        "floats have no batched kernel"
    );
}
