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
//! Tiles written straight into an activation-major output give each
//! activation the bits `Kernels::rows` gives it, at the weight rows asked
//! for; a class without such a store writes nothing and says so.

use crate::quants::k_blocks;
use crate::rng::Rng;
use tide_engine::kernels::{pack, ByAct, TILE_ROWS};
use tide_engine::quant::{Act, GgmlType};
use tide_engine::CpuClass;

#[test]
fn tiles_by_activation_equal_tiles_by_row() {
    let mut r = Rng(83);
    let n = 512;
    for ty in [GgmlType::Q4K, GgmlType::Q6K] {
        let count = 3 * TILE_ROWS;
        let block = if ty == GgmlType::Q4K { (144, [0, 2]) } else { (210, [208, 208]) };
        let rows: Vec<u8> =
            (0..count).flat_map(|_| k_blocks(&mut r, n, block.0, &block.1)).collect();
        let row_bytes = rows.len() / count;
        for batch in [16usize, 33] {
            let acts: Vec<Act> = (0..batch).map(|_| Act::quantize(ty, &r.floats(n, 2.5))).collect();
            let (kind, act_rows) = Act::rows(&acts).unwrap();
            let packed = pack(&act_rows, n);
            for class in CpuClass::ALL {
                let Some(k) = crate::cpu::table(*class) else { continue };
                let mut by_row = vec![f32::NAN; count * batch];
                k.rows(kind, &rows, row_bytes, &act_rows, &packed, &mut by_row);
                // The tiles land at weight rows 16.. of a wider output.
                let (first, width) = (TILE_ROWS, count + 2 * TILE_ROWS);
                let mut out = vec![-1f32; batch * width];
                let to = ByAct::new(&mut out, batch);
                // SAFETY: this call is the only writer.
                let done = unsafe {
                    k.rows_by_act(kind, (&rows, row_bytes), &act_rows, &packed, (&to, first))
                };
                assert_eq!(done, k.writes_by_act(kind), "{class:?} {ty:?}");
                for a in 0..batch {
                    let row = &out[a * width..(a + 1) * width];
                    for (j, v) in row.iter().enumerate() {
                        let want = match (done, j.checked_sub(first)) {
                            (true, Some(m)) if m < count => by_row[m * batch + a].to_bits(),
                            _ => (-1f32).to_bits(),
                        };
                        assert_eq!(
                            v.to_bits(),
                            want,
                            "{class:?} {ty:?} batch {batch} act {a} row {j}"
                        );
                    }
                }
                // Rows that are not whole tiles are refused, nothing written.
                let short = &rows[..(TILE_ROWS + 3) * row_bytes];
                let mut out = vec![-1f32; batch * width];
                let to = ByAct::new(&mut out, batch);
                // SAFETY: this call is the only writer.
                assert!(!unsafe {
                    k.rows_by_act(kind, (short, row_bytes), &act_rows, &packed, (&to, 0))
                });
                assert!(out.iter().all(|v| *v == -1.0));
            }
        }
    }
}
