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
//! Q4_K and Q6_K rows' block multipliers are f16: the row kernel of every class gives
//! the bits of the scalar class for every f16 bit pattern in either place,
//! infinities, NaNs and subnormals among them. Long rows give the scalar
//! bits too: a row of sixteen or seventeen blocks folds its terms in block
//! order, and since a few rows can agree by chance when the order changes,
//! many are checked. Q4_K and Q6_K rows taken four at a time, as a
//! decoding step takes them, give each row the bits it has alone.

use crate::quants::k_blocks;
use crate::rng::Rng;
use tide_engine::kernels::SCALAR;
use tide_engine::quant::{Act, GgmlType};
use tide_engine::CpuClass;

#[test]
fn every_f16_multiplier_gives_the_scalar_bits() {
    let mut r = Rng(103);
    let act = Act::quantize(GgmlType::Q4K, &r.floats(256, 2.5));
    let block = k_blocks(&mut r, 256, 144, &[0, 2]);
    let other = [block[0], block[1], block[2], block[3]];
    for class in CpuClass::ALL {
        let Some(k) = crate::cpu::table(*class) else { continue };
        for h in 0..=u16::MAX {
            for at in [0usize, 2] {
                let mut w = block.clone();
                w[..4].copy_from_slice(&other);
                w[at..at + 2].copy_from_slice(&h.to_le_bytes());
                let (got, want) = (act.dot(k, &w), act.dot(&SCALAR, &w));
                assert_eq!(got.to_bits(), want.to_bits(), "{class:?} f16 {h:#06x} at {at}");
            }
        }
    }
}

#[test]
fn every_f16_q6_k_multiplier_gives_the_scalar_bits() {
    let mut r = Rng(107);
    let act = Act::quantize(GgmlType::Q6K, &r.floats(256, 2.5));
    let block = k_blocks(&mut r, 256, 210, &[208]);
    for class in CpuClass::ALL {
        let Some(k) = crate::cpu::table(*class) else { continue };
        for h in 0..=u16::MAX {
            let mut w = block.clone();
            w[208..210].copy_from_slice(&h.to_le_bytes());
            let (got, want) = (act.dot(k, &w), act.dot(&SCALAR, &w));
            assert_eq!(got.to_bits(), want.to_bits(), "{class:?} f16 {h:#06x}");
        }
    }
}

#[test]
fn long_q4_k_rows_fold_in_block_order_on_every_class() {
    let mut r = Rng(5);
    for i in 0..64 {
        let n = 256 * (16 + i % 2);
        let row = k_blocks(&mut r, n, 144, &[0, 2]);
        let act = Act::quantize(GgmlType::Q4K, &r.floats(n, 2.0));
        let want = act.dot(&SCALAR, &row).to_bits();
        for class in CpuClass::ALL {
            if let Some(k) = crate::cpu::table(*class) {
                assert_eq!(act.dot(k, &row).to_bits(), want, "{class:?}");
            }
        }
    }
}

#[test]
fn k_rows_four_at_a_time_give_each_row_its_bits() {
    let mut r = Rng(11);
    let kinds = [(GgmlType::Q4K, 144, &[0usize, 2][..]), (GgmlType::Q6K, 210, &[208][..])];
    for (ty, block, d_at) in kinds {
        for (i, rows) in (1..=11).enumerate() {
            let n = 256 * [6, 17][i % 2];
            let row_bytes = n / 256 * block;
            let mut w = k_blocks(&mut r, n * rows, block, d_at);
            // An infinity, a NaN and a subnormal among the multipliers.
            let at = [d_at[0], row_bytes + d_at[d_at.len() - 1], 2 * block + d_at[0]];
            for (at, h) in at.into_iter().zip([0x7c00u16, 0x7e00, 0x0001]) {
                if at + 2 <= w.len() {
                    w[at..at + 2].copy_from_slice(&h.to_le_bytes());
                }
            }
            let act = Act::quantize(ty, &r.floats(n, 2.0));
            let want: Vec<u32> =
                w.chunks_exact(row_bytes).map(|row| act.dot(&SCALAR, row).to_bits()).collect();
            for class in CpuClass::ALL {
                let Some(k) = crate::cpu::table(*class) else { continue };
                let mut out = vec![0f32; rows];
                act.dot_rows(k, &w, row_bytes, &mut out);
                let got: Vec<u32> = out.iter().map(|v| v.to_bits()).collect();
                assert_eq!(got, want, "{ty:?} {class:?}, {rows} rows of {n}");
            }
        }
    }
}
