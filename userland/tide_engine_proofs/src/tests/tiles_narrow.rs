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
//! The VNNI Q4_K sums formed 256 bits at a time (`prefer_narrow`), as a
//! CPU that runs 512-bit instructions in halves takes them, give the bits
//! the 512-bit form and the scalar row kernel give, for batches that fill
//! the tile groups, leave them short and span several.

use crate::quants::k_blocks;
use crate::rng::Rng;
use tide_engine::kernels::{pack, prefer_narrow, SCALAR, TILE_ROWS};
use tide_engine::quant::{Act, GgmlType};
use tide_engine::CpuClass;

#[test]
fn narrow_q4_k_sums_equal_the_row_kernels() {
    let Some(k) = crate::cpu::table(CpuClass::X86Vnni) else { return };
    let mut r = Rng(67);
    let n = 768;
    let rows: Vec<u8> = (0..TILE_ROWS).flat_map(|_| k_blocks(&mut r, n, 144, &[0, 2])).collect();
    let row_bytes = rows.len() / TILE_ROWS;
    for batch in [16usize, 17, 32, 40, 48] {
        let acts: Vec<Act> =
            (0..batch).map(|_| Act::quantize(GgmlType::Q4K, &r.floats(n, 2.5))).collect();
        let (kind, act_rows) = Act::rows(&acts).unwrap();
        let want: Vec<u32> = rows
            .chunks_exact(row_bytes)
            .flat_map(|row| acts.iter().map(|a| a.dot(&SCALAR, row).to_bits()))
            .collect();
        let packed = pack(&act_rows, n);
        for narrow in [true, false] {
            prefer_narrow(narrow);
            let mut out = vec![f32::NAN; TILE_ROWS * batch];
            k.rows16(kind, &rows, row_bytes, &act_rows, &packed, &mut out);
            let got: Vec<u32> = out.iter().map(|v| v.to_bits()).collect();
            assert_eq!(got, want, "narrow {narrow} batch {batch}");
        }
    }
    prefer_narrow(false);
}
