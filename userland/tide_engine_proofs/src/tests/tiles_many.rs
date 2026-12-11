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
//! Many rows at once (`Kernels::rows`), whole tiles of sixteen met by each
//! pair of activation groups in turn, give each output the bits the scalar
//! row kernel gives it; rows that are not whole tiles go row by row and
//! give the same.

use crate::quants::{k_blocks, q8_0};
use crate::rng::Rng;
use tide_engine::kernels::{pack, SCALAR, TILE_ROWS};
use tide_engine::quant::{Act, GgmlType};
use tide_engine::CpuClass;

#[test]
fn whole_tiles_and_spare_rows_equal_the_row_kernels() {
    let mut r = Rng(71);
    let n = 512;
    for ty in [GgmlType::Q4K, GgmlType::Q6K, GgmlType::Q8_0] {
        let most = 4 * TILE_ROWS;
        let rows: Vec<u8> = (0..most)
            .flat_map(|_| match ty {
                GgmlType::Q4K => k_blocks(&mut r, n, 144, &[0, 2]),
                GgmlType::Q6K => k_blocks(&mut r, n, 210, &[208]),
                _ => q8_0(&r.floats(n, 0.6)),
            })
            .collect();
        let row_bytes = rows.len() / most;
        for batch in [16usize, 33, 48] {
            let acts: Vec<Act> = (0..batch).map(|_| Act::quantize(ty, &r.floats(n, 2.5))).collect();
            let (kind, act_rows) = Act::rows(&acts).unwrap();
            let packed = pack(&act_rows, n);
            for count in [64usize, 48, 40, 32] {
                let w = &rows[..count * row_bytes];
                let want: Vec<u32> = w
                    .chunks_exact(row_bytes)
                    .flat_map(|row| acts.iter().map(|a| a.dot(&SCALAR, row).to_bits()))
                    .collect();
                for class in CpuClass::ALL {
                    let Some(k) = crate::cpu::table(*class) else { continue };
                    let mut out = vec![f32::NAN; count * batch];
                    k.rows(kind, w, row_bytes, &act_rows, &packed, &mut out);
                    let got: Vec<u32> = out.iter().map(|v| v.to_bits()).collect();
                    assert_eq!(got, want, "{class:?} {ty:?} rows {count} batch {batch}");
                }
            }
        }
    }
}
