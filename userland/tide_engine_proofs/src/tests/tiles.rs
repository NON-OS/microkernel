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
//! Sixteen rows at a time, tiled where a class tiles, give each output the
//! bits the scalar row kernel gives it, for batches that fill the tile
//! groups, leave them short, and span several; and the packed layout is
//! the one the tile loads read.

use crate::quants::{k_blocks, q8_0};
use crate::quants_q5::q5_0;
use crate::rng::Rng;
use tide_engine::kernels::{pack, ActRow, SCALAR, TILE_ROWS};
use tide_engine::quant::{Act, GgmlType};
use tide_engine::CpuClass;

#[test]
fn packed_four_values_per_lane() {
    let qs: Vec<Vec<i8>> = (0..3).map(|a| (0..8).map(|v| (10 * a + v) as i8).collect()).collect();
    let rows: Vec<ActRow> = qs.iter().map(|q| ActRow { d: &[], qs: q, bsums: &[] }).collect();
    let p = pack(&rows, 8);
    assert_eq!(p.len(), TILE_ROWS * 8);
    // Values 0..4 of activations 0, 1, 2, then the padding, then values 4..8.
    assert_eq!(&p[..12], &[0, 1, 2, 3, 10, 11, 12, 13, 20, 21, 22, 23]);
    assert!(p[12..64].iter().all(|v| *v == 0));
    assert_eq!(&p[64..72], &[4, 5, 6, 7, 14, 15, 16, 17]);
}

#[test]
fn sixteen_rows_equal_the_row_kernels() {
    let mut r = Rng(41);
    let n = 768;
    let mut tiled = 0;
    for ty in [GgmlType::Q8_0, GgmlType::Q5_0, GgmlType::Q4K, GgmlType::Q6K] {
        let rows: Vec<u8> = (0..TILE_ROWS)
            .flat_map(|_| match ty {
                GgmlType::Q8_0 => q8_0(&r.floats(n, 0.6)),
                GgmlType::Q5_0 => {
                    q5_0(&r.bytes(n).iter().map(|b| b % 32).collect::<Vec<_>>(), 0.01)
                }
                GgmlType::Q4K => k_blocks(&mut r, n, 144, &[0, 2]),
                _ => k_blocks(&mut r, n, 210, &[208]),
            })
            .collect();
        let row_bytes = rows.len() / TILE_ROWS;
        for batch in [1usize, 5, 16, 17, 40] {
            let acts: Vec<Act> = (0..batch).map(|_| Act::quantize(ty, &r.floats(n, 2.5))).collect();
            let (kind, act_rows) = Act::rows(&acts).unwrap();
            let want: Vec<u32> = rows
                .chunks_exact(row_bytes)
                .flat_map(|row| acts.iter().map(|a| a.dot(&SCALAR, row).to_bits()))
                .collect();
            let packed = pack(&act_rows, n);
            for class in CpuClass::ALL {
                let Some(k) = crate::cpu::table(*class) else { continue };
                tiled += k.tiled(kind) as usize;
                let mut out = vec![f32::NAN; TILE_ROWS * batch];
                k.rows16(kind, &rows, row_bytes, &act_rows, &packed, &mut out);
                let got: Vec<u32> = out.iter().map(|v| v.to_bits()).collect();
                assert_eq!(got, want, "{class:?} {ty:?} batch {batch}");
            }
        }
    }
    // The tile units, and AVX-512 VNNI, AVX-512BW and AVX2, which form
    // The tiles of Q4_K.
    let tilers = [
        CpuClass::X86V3,
        CpuClass::X86Avx512,
        CpuClass::X86Amx,
        CpuClass::X86Vnni,
        CpuClass::ArmSme,
    ];
    let units = tilers.map(|c| crate::cpu::table(c).is_some());
    assert_eq!(tiled > 0, units.contains(&true), "tiles ran exactly where a class forms them");
}

/// A tile kernel takes the length of a row from its bytes. Activations shorter
/// than the rows are not tiled, so no tile load reads past the packed
/// batch: every class gives what its row kernels give those rows.
#[test]
fn rows_longer_than_the_activations_are_not_tiled() {
    let mut r = Rng(43);
    let rows: Vec<u8> = (0..TILE_ROWS).flat_map(|_| q8_0(&r.floats(64, 0.6))).collect();
    let row_bytes = rows.len() / TILE_ROWS;
    let acts: Vec<Act> =
        (0..4).map(|_| Act::quantize(GgmlType::Q8_0, &r.floats(32, 2.5))).collect();
    let (kind, act_rows) = Act::rows(&acts).unwrap();
    let packed = pack(&act_rows, 32);
    assert_eq!(tide_engine::kernels::row_values(kind, row_bytes), Some(64));
    for class in CpuClass::ALL {
        let Some(k) = crate::cpu::table(*class) else { continue };
        let mut want = vec![0f32; TILE_ROWS * 4];
        for (row, o) in rows.chunks_exact(row_bytes).zip(want.chunks_exact_mut(4)) {
            k.batch(kind, row, &act_rows, o);
        }
        let mut out = vec![f32::NAN; TILE_ROWS * 4];
        k.rows16(kind, &rows, row_bytes, &act_rows, &packed, &mut out);
        let bits = |v: &[f32]| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
        assert_eq!(bits(&out), bits(&want), "{class:?}");
    }
}
